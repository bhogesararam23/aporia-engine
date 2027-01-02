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
use std::ops::{Deref, DerefMut};

/// Up to this many inputs, a gradient needs no memory of its own.
const FEW: usize = 3;

/// A slope for each input. Every value carries one and is copied often, and a long proof spent a quarter of its
/// instructions asking for memory and giving it back (#291); most models have no more inputs than [`FEW`].
#[derive(Clone, Debug)]
pub enum Slopes {
    Few(u8, [Interval; FEW]),
    Many(Vec<Interval>),
}

impl Slopes {
    pub fn zeros(count: usize) -> Self {
        (0..count).map(|_| Interval::ZERO).collect()
    }
}

impl Deref for Slopes {
    type Target = [Interval];

    fn deref(&self) -> &[Interval] {
        match self {
            Self::Few(count, all) => &all[..usize::from(*count)],
            Self::Many(all) => all,
        }
    }
}

impl DerefMut for Slopes {
    fn deref_mut(&mut self) -> &mut [Interval] {
        match self {
            Self::Few(count, all) => &mut all[..usize::from(*count)],
            Self::Many(all) => all,
        }
    }
}

impl FromIterator<Interval> for Slopes {
    fn from_iter<T: IntoIterator<Item = Interval>>(slopes: T) -> Self {
        let mut rest = slopes.into_iter();
        let mut few = [Interval::ZERO; FEW];
        for count in 0..FEW {
            match rest.next() {
                Some(slope) => few[count] = slope,
                None => return Self::Few(count as u8, few),
            }
        }
        match rest.next() {
            None => Self::Few(FEW as u8, few),
            Some(next) => Self::Many(few.into_iter().chain([next]).chain(rest).collect()),
        }
    }
}

/// The derivative with respect to each input, over the whole box.
pub type Gradient = Option<Slopes>;

/// `sum of factor * gradient` over the parts.
fn combine(parts: &[(Interval, &Gradient)]) -> Gradient {
    let length = parts.first()?.1.as_ref()?.len();
    let mut out = Slopes::zeros(length);
    for (factor, gradient) in parts {
        for (total, slope) in out.iter_mut().zip(gradient.as_ref()?.iter()) {
            if *slope != Interval::ZERO {
                *total = total.add(&factor.mul(slope, Exact), Exact);
            }
        }
    }
    Some(out)
}

fn hull(a: &Gradient, b: &Gradient) -> Gradient {
    let (a, b) = (a.as_ref()?, b.as_ref()?);
    Some(a.iter().zip(b.iter()).map(|(x, y)| x.hull(y)).collect())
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
