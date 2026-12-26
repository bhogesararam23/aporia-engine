//! Enclosures of the derivatives, carried along with the values (forward automatic differentiation).
//!
//! A plain interval forgets that two occurrences of `x` are the same number, so `x - x * x` on a box
//! comes out wider than it is, and halving the box only halves the excess. With the derivatives the
//! mean value theorem gives a second enclosure, `f(m) + f'(box) * (box - m)`, whose excess falls with the
//! square of the width.
//!
//! A gradient is absent where the expression has no derivative that could be enclosed, such as at a
//! jump of `floor`. Where a function has a corner (`abs`, `min`, `max`) the slopes of both sides are
//! taken together, which is Clarke's generalised gradient; the mean value theorem holds for it.

use crate::interval::{Interval, Reading::Exact};
use crate::value::{Defined, Value};
use aporia_ir::{Binop, Builtin, Unop};

/// The derivative with respect to each input, over the whole box.
pub type Gradient = Option<Vec<Interval>>;

/// `sum of factor * gradient` over the parts.
fn combine(parts: &[(Interval, &Gradient)]) -> Gradient {
    let length = parts.first()?.1.as_ref()?.len();
    let mut out = vec![Interval::ZERO; length];
    for (factor, gradient) in parts {
        for (total, slope) in out.iter_mut().zip(gradient.as_ref()?) {
            if *slope != Interval::ZERO {
                *total = total.add(&factor.mul(slope, Exact), Exact);
            }
        }
    }
    Some(out)
}

fn hull(a: &Gradient, b: &Gradient) -> Gradient {
    let (a, b) = (a.as_ref()?, b.as_ref()?);
    Some(a.iter().zip(b).map(|(x, y)| x.hull(y)).collect())
}

/// A gradient that is zero in every direction: the operand does not depend on the inputs.
fn constant(g: &Gradient) -> bool {
    g.as_ref()
        .is_some_and(|g| g.iter().all(|slope| *slope == Interval::ZERO))
}

fn inverse(x: Interval) -> Option<Interval> {
    Interval::ONE.div(&x, Exact)
}

pub fn binary(op: Binop, a: (&Value, &Gradient), b: (&Value, &Gradient), out: &Value) -> Gradient {
    let one = Interval::ONE;
    let ((x, dx), (y, dy)) = ((a.0.range, a.1), (b.0.range, b.1));
    if out.defined != Defined::Everywhere {
        return None;
    }
    match op {
        Binop::Add => combine(&[(one, dx), (one, dy)]),
        Binop::Sub => combine(&[(one, dx), (one.neg(), dy)]),
        Binop::Mul => combine(&[(y, dx), (x, dy)]),
        Binop::Div => {
            let per = inverse(y)?;
            combine(&[(per, dx), (out.range.mul(&per, Exact).neg(), dy)])
        }
        Binop::Min | Binop::Max => {
            let below = (x.hi <= y.lo, y.hi <= x.lo);
            match (op, below) {
                (Binop::Min, (true, _)) | (Binop::Max, (_, true)) => dx.clone(),
                (Binop::Min, (_, true)) | (Binop::Max, (true, _)) => dy.clone(),
                _ => hull(dx, dy),
            }
        }
        Binop::Pow => power((x, dx), (y, dy), out.range),
        _ => None,
    }
}

/// `d(x^y) = y x^(y-1) dx` for a fixed exponent, and through the logarithm for a fixed base.
fn power(x: (Interval, &Gradient), y: (Interval, &Gradient), out: Interval) -> Gradient {
    use crate::elementary as f;
    if constant(y.1) && y.0.is_point() {
        let n = y.0.lo;
        let slope = if n.fract() == 0.0 && (1.0..=4096.0).contains(&n) {
            f::powi(x.0, n as u32 - 1)
        } else {
            out.div(&x.0, Exact)?
        };
        return combine(&[(y.0.mul(&slope, Exact), x.1)]);
    }
    if x.0.lo <= 0.0 {
        return None;
    }
    let by_base = y.0.mul(&out.div(&x.0, Exact)?, Exact);
    let by_exponent = out.mul(&f::ln(x.0), Exact);
    combine(&[(by_base, x.1), (by_exponent, y.1)])
}

pub fn unary(op: Unop, a: (&Value, &Gradient), out: &Value) -> Gradient {
    use crate::elementary as f;
    let x = a.0.range;
    let y = out.range;
    if out.defined != Defined::Everywhere {
        return None;
    }
    let slope = match op {
        Unop::Neg => Interval::ONE.neg(),
        Unop::Abs if x.lo >= 0.0 => Interval::ONE,
        Unop::Abs if x.hi <= 0.0 => Interval::ONE.neg(),
        Unop::Abs => Interval::new(-1.0, 1.0),
        Unop::Sqrt => inverse(y.add(&y, Exact))?,
        Unop::Cbrt => inverse(Interval::point(3.0).mul(&y.square(Exact), Exact))?,
        Unop::Exp => y,
        Unop::Ln => inverse(x)?,
        Unop::Log2 => inverse(x.mul(&f::ln(Interval::point(2.0)), Exact))?,
        Unop::Log10 => inverse(x.mul(&f::ln(Interval::point(10.0)), Exact))?,
        Unop::Sin => f::cos(x),
        Unop::Cos => f::sin(x).neg(),
        Unop::Tan => Interval::ONE.add(&y.square(Exact), Exact),
        Unop::Asin | Unop::Acos => {
            let across = Interval::ONE.sub(&x.square(Exact), Exact).sqrt(Exact);
            let slope = inverse(across)?;
            if op == Unop::Asin { slope } else { slope.neg() }
        }
        Unop::Atan => inverse(Interval::ONE.add(&x.square(Exact), Exact))?,
        Unop::Sinh => f::cosh(x),
        Unop::Cosh => f::sinh(x),
        Unop::Tanh => Interval::ONE.sub(&y.square(Exact), Exact),
        // Steps have no slope at the step; away from one the value does not change at all.
        _ if constant(a.1) || y.is_point() => Interval::ZERO,
        _ => return None,
    };
    combine(&[(slope, a.1)])
}

pub fn call(builtin: Builtin, args: &[(Value, Gradient)], out: &Value) -> Gradient {
    if out.defined != Defined::Everywhere {
        return None;
    }
    if args.iter().all(|a| constant(&a.1)) {
        return args.first()?.1.clone();
    }
    match (builtin, args) {
        (Builtin::Hypot, [a, b]) => {
            let per = inverse(out.range)?;
            combine(&[
                (a.0.range.mul(&per, Exact), &a.1),
                (b.0.range.mul(&per, Exact), &b.1),
            ])
        }
        (Builtin::Fma, [a, b, c]) => {
            combine(&[(b.0.range, &a.1), (a.0.range, &b.1), (Interval::ONE, &c.1)])
        }
        (Builtin::Lerp, [a, b, t]) => {
            let rest = Interval::ONE.sub(&t.0.range, Exact);
            let span = b.0.range.sub(&a.0.range, Exact);
            combine(&[(rest, &a.1), (t.0.range, &b.1), (span, &t.1)])
        }
        _ => None,
    }
}
