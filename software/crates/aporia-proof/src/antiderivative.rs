//! Whether a formula is an antiderivative of another (#250): where it breaks, and where its derivative is
//! something else.
//!
//! The formula is differentiated as on paper. Two things are then asked of the numbers, both in interval
//! arithmetic, so that what is found is proven. Is the formula defined, and so continuous, over the whole range?
//! Its functions are all continuous where they are defined, and a formula that jumps does so where something in it
//! is not: a tangent at its pole, a quotient by zero. And is there a point where the derivative and the integrand
//! certainly differ? What neither question finds is not thereby right.

use crate::hypothesis::expression::{E, Expr, add, bin, div, has, mul, neg, num, sub, un};
use crate::hypothesis::solve::Solver;
use crate::hypothesis::write::{tidy, written};
use crate::interval::{Interval, Reading};
use crate::value::{Arithmetic, Defined, Value};
use aporia_ir::{Binop, Domain, Model, Unop};

/// Points at which the derivative and the integrand are compared.
const POINTS: u32 = 4000;

/// A part of the range is not divided into parts smaller than this, of the whole.
const FINEST: f64 = 1e-9;

/// More parts than this that are still being divided are taken as they are.
const MOST_PARTS: usize = 2000;

/// What was found out. Ranges are pairs of ends, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Examined {
    /// The derivative of the formula, written as a model writes it.
    pub derivative: String,
    /// Where the formula could not be shown to be defined: it may jump there.
    pub breaks: Vec<(f64, f64)>,
    /// Where the derivative is certainly not the integrand.
    pub differs: Vec<(f64, f64)>,
    /// The rest of the range.
    pub right: Vec<(f64, f64)>,
    /// The largest difference between the two that was seen where none is certain.
    pub largest: f64,
}

impl Examined {
    /// Whether something was found that makes the formula wrong on this range. A formula may be undefined at an
    /// end of it, as `x ln x` is at 0.
    #[must_use]
    pub fn refuted(&self, lo: f64, hi: f64) -> bool {
        let finest = (hi - lo) * 4.0 * FINEST;
        let inside = |&(a, b): &(f64, f64)| b - a > finest || (a > lo && b < hi);
        !self.differs.is_empty() || self.breaks.iter().any(inside)
    }
}

fn two() -> Expr {
    num(2.0)
}

fn square(a: &Expr) -> Expr {
    bin(Binop::Pow, a.clone(), two())
}

/// The derivative by the input.
fn derivative(e: &Expr) -> Result<Expr, String> {
    if !has(e, 0) {
        return Ok(num(0.0));
    }
    Ok(match &**e {
        E::Num(_) => num(0.0),
        E::Var(_) => num(1.0),
        E::Un(op, a) => {
            let inner = derivative(a)?;
            let a = a.clone();
            let one_less = sub(num(1.0), square(&a));
            match op {
                Unop::Neg => neg(inner),
                Unop::Abs => mul(inner, div(un(Unop::Abs, a.clone()), a)),
                Unop::Sqrt => div(inner, mul(two(), un(Unop::Sqrt, a))),
                Unop::Cbrt => div(inner, mul(num(3.0), square(&un(Unop::Cbrt, a)))),
                Unop::Exp => mul(un(Unop::Exp, a), inner),
                Unop::Ln => div(inner, a),
                Unop::Log2 => div(inner, mul(a, un(Unop::Ln, two()))),
                Unop::Log10 => div(inner, mul(a, un(Unop::Ln, num(10.0)))),
                Unop::Sin => mul(un(Unop::Cos, a), inner),
                Unop::Cos => neg(mul(un(Unop::Sin, a), inner)),
                Unop::Tan => div(inner, square(&un(Unop::Cos, a))),
                Unop::Asin => div(inner, un(Unop::Sqrt, one_less)),
                Unop::Acos => neg(div(inner, un(Unop::Sqrt, one_less))),
                Unop::Atan => div(inner, add(num(1.0), square(&a))),
                Unop::Sinh => mul(un(Unop::Cosh, a), inner),
                Unop::Cosh => mul(un(Unop::Sinh, a), inner),
                Unop::Tanh => div(inner, square(&un(Unop::Cosh, a))),
                other => return Err(format!("`{}` cannot be differentiated", other.name())),
            }
        }
        E::Bin(op, a, b) => {
            let (da, db) = (derivative(a)?, derivative(b)?);
            let (a, b) = (a.clone(), b.clone());
            match op {
                Binop::Add => add(da, db),
                Binop::Sub => sub(da, db),
                Binop::Mul => add(mul(da, b), mul(a, db)),
                Binop::Div if !has(&b, 0) => div(da, b),
                Binop::Div => div(sub(mul(da, b.clone()), mul(a, db)), square(&b)),
                // x^k, with k the same everywhere.
                Binop::Pow if !has(&b, 0) => {
                    let lower = match *b {
                        E::Num(k) => num(k - 1.0),
                        _ => sub(b.clone(), num(1.0)),
                    };
                    let power = match *lower {
                        E::Num(1.0) => a,
                        _ => bin(Binop::Pow, a, lower),
                    };
                    mul(mul(b, power), da)
                }
                // c^u, and u^v.
                Binop::Pow => {
                    let value = bin(Binop::Pow, a.clone(), b.clone());
                    let logarithm = un(Unop::Ln, a.clone());
                    mul(value, add(mul(db, logarithm), div(mul(b, da), a)))
                }
                _ => return Err("`min` and `max` cannot be differentiated".to_string()),
            }
        }
    })
}

fn value(e: &E, over: Interval) -> Value {
    Solver::value(e, &[over], &mut Arithmetic::new(Reading::Exact))
}

/// The parts of the range where `e` is not shown to be defined, neighbours taken together.
fn undefined(e: &E, lo: f64, hi: f64) -> Vec<(f64, f64)> {
    let defined = |a: f64, b: f64| value(e, Interval::new(a, b)).defined == Defined::Everywhere;
    let mut parts = vec![(lo, hi)];
    // Those that are not divided further.
    let mut taken = Vec::new();
    while !parts.is_empty() {
        let mut next = Vec::new();
        for (a, b) in parts {
            if defined(a, b) {
                continue;
            }
            let middle = f64::midpoint(a, b);
            // Where nothing is defined at the ends or between them, there is no edge to look for.
            let nothing = [a, middle, b].iter().all(|&at| !defined(at, at));
            if nothing || b - a <= (hi - lo) * FINEST {
                taken.push((a, b));
            } else {
                next.extend([(a, middle), (middle, b)]);
            }
        }
        if next.len() > MOST_PARTS {
            taken.append(&mut next);
        }
        parts = next;
    }
    taken.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut joined: Vec<(f64, f64)> = Vec::new();
    for (a, b) in taken {
        match joined.last_mut() {
            Some(last) if a <= last.1 => last.1 = b,
            _ => joined.push((a, b)),
        }
    }
    joined
}

/// Where the derivative certainly differs from the integrand, and the largest difference seen elsewhere.
fn differences(difference: &E, lo: f64, hi: f64) -> (Vec<(f64, f64)>, f64) {
    let mut ranges: Vec<(f64, f64)> = Vec::new();
    let mut largest: f64 = 0.0;
    let mut open = false;
    for k in 0..=POINTS {
        let at = lo + (hi - lo) * f64::from(k) / f64::from(POINTS);
        let seen = value(difference, Interval::point(at.clamp(lo, hi)));
        // At a single point of no derivative or no integrand nothing is learnt.
        if seen.defined != Defined::Everywhere {
            open = false;
            continue;
        }
        let range = seen.range;
        if range.lo > 0.0 || range.hi < 0.0 {
            match ranges.last_mut() {
                Some(last) if open => last.1 = at,
                _ => ranges.push((at, at)),
            }
            open = true;
        } else {
            largest = largest.max(range.lo.abs().max(range.hi.abs()));
            open = false;
        }
    }
    (ranges, largest)
}

/// What is left of the range when `taken` is out of it.
fn without(lo: f64, hi: f64, taken: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut sorted = taken.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut from = lo;
    for (a, b) in sorted {
        if a > from {
            out.push((from, a));
        }
        from = from.max(b);
    }
    if hi > from {
        out.push((from, hi));
    }
    out
}

/// Examine the model's first rule, `F >= f`, as the question whether `F` is an antiderivative of `f` over the
/// range of the one input.
///
/// # Errors
/// When the model is not of that kind, or `F` has something in it that cannot be differentiated.
pub fn examine(model: &Model) -> Result<Examined, String> {
    let [input] = &model.params[..] else {
        return Err("one variable is needed".to_string());
    };
    let Domain::Interval { lo, hi } = input.domain else {
        return Err("the variable needs a range with two ends".to_string());
    };
    if !(lo.is_finite() && hi.is_finite() && lo < hi) {
        return Err("the variable needs a range with two ends".to_string());
    }
    let claims = crate::hypothesis::claims(model, 0)
        .filter(|c| c.len() == 1)
        .ok_or("only the language's arithmetic and its smooth functions can be checked")?;
    let (formula, _, integrand) = &claims[0];
    let slope = tidy(&derivative(formula)?);
    let difference = sub(slope.clone(), integrand.clone());
    let mut text = String::new();
    written(&slope, std::slice::from_ref(&input.name), 0, &mut text);
    let breaks = undefined(formula, lo, hi);
    let (differs, largest) = differences(&difference, lo, hi);
    let taken: Vec<(f64, f64)> = breaks.iter().chain(&differs).copied().collect();
    Ok(Examined {
        derivative: text,
        right: without(lo, hi, &taken),
        breaks,
        differs,
        largest,
    })
}
