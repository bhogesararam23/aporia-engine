//! The condition as it is written in a model, and the numbers in it as simply as they can be.

use super::expression::{E, Expr, add, bin, div, inputs_of, is, mul, neg, num, sub, un};
use super::solve::{Condition, Solver};
use crate::exact::Rational;
use aporia_ir::{Binop, Unop};
use std::fmt::Write as _;

/// The value of an expression of numbers, if it is a fraction.
pub(crate) fn exact(e: &E) -> Option<Rational> {
    let value = match e {
        E::Num(v) => Rational::of(*v)?,
        E::Un(Unop::Neg, a) => exact(a)?.neg(),
        E::Var(_) | E::Un(..) => return None,
        E::Bin(op, a, b) => {
            let (a, b) = (exact(a)?, exact(b)?);
            match op {
                Binop::Add => a.plus(&b),
                Binop::Sub => a.minus(&b),
                Binop::Mul => a.times(&b),
                Binop::Div => a.over(&b)?,
                Binop::Pow => {
                    let k = b.as_whole()?;
                    let size = u32::try_from(k.unsigned_abs()).ok().filter(|&k| k <= 64)?;
                    let power = a.power(size);
                    if k < 0 {
                        Rational::one().over(&power)?
                    } else {
                        power
                    }
                }
                _ => return None,
            }
        }
    };
    (value.digits() < 200).then_some(value)
}

/// The name that the language has for a number that no decimal is.
fn name_of(v: f64) -> Option<&'static str> {
    use std::f64::consts::{E, PI, SQRT_2, TAU};
    [(PI, "pi"), (TAU, "tau"), (E, "e"), (SQRT_2, "sqrt2")]
        .into_iter()
        .find_map(|(value, name)| (v == value).then_some(name))
}

/// A number that is a fraction, so that both this crate and Lean can calculate with it.
fn constant(e: &E) -> bool {
    let mut used = Vec::new();
    inputs_of(e, &mut used);
    used.is_empty() && !names_a_constant(e) && exact(e).is_some()
}

/// Whether `pi`, a root of two or the like stands in it, which Lean does not read as a fraction.
fn names_a_constant(e: &E) -> bool {
    match e {
        E::Num(v) => name_of(v.abs()).is_some(),
        E::Var(_) => false,
        E::Un(_, a) => names_a_constant(a),
        E::Bin(_, a, b) => names_a_constant(a) || names_a_constant(b),
    }
}

/// A sum of inputs, each taken a fixed number of times, and of numbers.
pub(crate) fn is_linear(e: &E) -> bool {
    match e {
        E::Var(_) => true,
        E::Un(Unop::Neg, a) => is_linear(a),
        E::Bin(Binop::Add | Binop::Sub, a, b) => is_linear(a) && is_linear(b),
        E::Bin(Binop::Mul, a, b) => (constant(a) && is_linear(b)) || (constant(b) && is_linear(a)),
        E::Bin(Binop::Div, a, b) => is_linear(a) && constant(b),
        _ => constant(e),
    }
}

/// A fraction as a decimal, when it ends within twelve places.
pub(crate) fn decimal(value: &Rational) -> Option<String> {
    let mut scale = 1_i64;
    for places in 0..=12 {
        let scaled = value.times(&Rational::whole(scale));
        if scaled.is_whole() {
            let digits = scaled.as_whole()?;
            let sign = if digits < 0 { "-" } else { "" };
            let digits = digits.unsigned_abs();
            let unit = scale.unsigned_abs();
            return Some(if places == 0 {
                format!("{sign}{digits}")
            } else {
                format!("{sign}{}.{:0places$}", digits / unit, digits % unit)
            });
        }
        scale *= 10;
    }
    None
}

/// The number a constant expression is, if a double holds it exactly.
pub(crate) fn folded(e: &E) -> Option<f64> {
    let value = exact(e)?;
    let v: f64 = decimal(&value)?.parse().ok()?;
    (Rational::of(v)? == value).then_some(v)
}

/// A function of a value, without what undoes itself.
pub(crate) fn function(op: Unop, a: Expr) -> Expr {
    let root = |v: f64, r: f64, degree: u32| {
        let back = Rational::of(r)?.power(degree);
        (back == Rational::of(v)?).then(|| num(r))
    };
    match (op, &*a) {
        (Unop::Neg, _) => return neg(a),
        (Unop::Ln | Unop::Log10 | Unop::Log2, E::Num(v)) if *v == 1.0 => return num(0.0),
        (Unop::Log10, E::Num(v)) => {
            if let Some(k) = (1..=22).find(|&k| 10_f64.powi(k) == *v) {
                return num(f64::from(k));
            }
        }
        (Unop::Log2, E::Num(v)) => {
            if let Some(k) = (-60..=60).find(|&k| 2_f64.powi(k) == *v) {
                return num(f64::from(k));
            }
        }
        (Unop::Sqrt, E::Num(v)) => {
            if let Some(r) = root(*v, v.sqrt(), 2) {
                return r;
            }
        }
        (Unop::Cbrt, E::Num(v)) => {
            if let Some(r) = root(*v, v.cbrt(), 3) {
                return r;
            }
        }
        (Unop::Ln, E::Un(Unop::Exp, u)) | (Unop::Exp, E::Un(Unop::Ln, u)) => return u.clone(),
        (Unop::Log10, E::Un(Unop::Exp, u)) => return div(u.clone(), un(Unop::Ln, num(10.0))),
        _ => {}
    }
    un(op, a)
}

pub(crate) fn operation(op: Binop, a: Expr, b: Expr) -> Expr {
    // The same with its sign taken off, if it is a negative number or a fraction with one above.
    let below_zero = |e: &Expr| match &**e {
        E::Num(v) if *v < 0.0 => Some(num(-v)),
        E::Bin(Binop::Div, top, under) => match **top {
            E::Num(v) if v < 0.0 => Some(div(num(-v), under.clone())),
            _ => None,
        },
        _ => None,
    };
    // `n * (c / k)` as `(n c) / k`.
    let into_fraction = |n: &Expr, f: &Expr| {
        let E::Bin(Binop::Div, top, under) = &**f else {
            return None;
        };
        let (E::Num(_), E::Num(_)) = (&**n, &**top) else {
            return None;
        };
        let above = folded(&bin(Binop::Mul, n.clone(), top.clone()))?;
        Some(div(num(above), under.clone()))
    };
    // `(u * c) * d` as `u * (c d)`.
    let together = |a: &Expr, b: &Expr| {
        let E::Bin(Binop::Mul, u, c) = &**a else {
            return None;
        };
        let (E::Num(_), E::Num(_)) = (&**c, &**b) else {
            return None;
        };
        let factor = folded(&bin(Binop::Mul, c.clone(), b.clone()))?;
        Some(mul(u.clone(), num(factor)))
    };
    match op {
        Binop::Mul if is(&b, -1.0) => neg(a),
        Binop::Add => match (below_zero(&b), &*b) {
            (Some(size), _) => sub(a, size),
            (None, E::Un(Unop::Neg, inner)) => sub(a, inner.clone()),
            _ => add(a, b),
        },
        Binop::Sub => match below_zero(&b) {
            Some(size) => add(a, size),
            None => sub(a, b),
        },
        Binop::Mul if a == b && !matches!(*a, E::Num(_)) => bin(Binop::Pow, a, num(2.0)),
        Binop::Mul => into_fraction(&a, &b)
            .or_else(|| into_fraction(&b, &a))
            .or_else(|| together(&a, &b))
            .unwrap_or_else(|| mul(a, b)),
        // `(c * u) / c` is `u`.
        Binop::Div => match &*b {
            E::Num(c) if *c != 0.0 && matches!(&*a, E::Bin(Binop::Mul, k, _) if is(k, *c)) => {
                match &*a {
                    E::Bin(_, _, u) => u.clone(),
                    _ => div(a, b),
                }
            }
            // Dividing by a fraction is multiplying by it upside down.
            E::Bin(Binop::Div, top, under) if matches!(**top, E::Num(_)) => {
                div(mul(a, under.clone()), top.clone())
            }
            _ => div(a, b),
        },
        Binop::Pow => {
            let one_over =
                |k: f64| matches!(&*b, E::Bin(Binop::Div, n, d) if is(n, 1.0) && is(d, k));
            if is(&b, 1.0) {
                a
            } else if is(&b, 0.5) || one_over(2.0) {
                function(Unop::Sqrt, a)
            } else if one_over(3.0) {
                function(Unop::Cbrt, a)
            } else {
                bin(Binop::Pow, a, b)
            }
        }
        _ => bin(op, a, b),
    }
}

/// The same number, written more simply.
pub(crate) fn tidy(e: &Expr) -> Expr {
    let simpler = match &**e {
        E::Num(_) | E::Var(_) => return e.clone(),
        E::Un(op, a) => match folded(e) {
            Some(v) => return num(v),
            None => function(*op, tidy(a)),
        },
        E::Bin(op, a, b) => match folded(e) {
            Some(v) => return num(v),
            None => operation(*op, tidy(a), tidy(b)),
        },
    };
    folded(&simpler).map_or(simpler, num)
}

/// A number as it is written in a model.
pub(crate) fn numeral(v: f64) -> String {
    let size = v.abs();
    if let Some(name) = name_of(v) {
        name.to_string()
    } else if size >= 1e16 || (v != 0.0 && size < 1e-4) {
        format!("{v:e}")
    } else {
        format!("{v}")
    }
}

pub(crate) fn strength(op: Binop) -> u8 {
    match op {
        Binop::Add | Binop::Sub => 1,
        Binop::Mul | Binop::Div => 2,
        Binop::Pow => 4,
        _ => 5,
    }
}

/// An expression as it is written in a model. `outer` is how strongly what is around it binds.
pub(crate) fn written(e: &E, names: &[String], outer: u8, out: &mut String) {
    match e {
        E::Num(v) => {
            if *v < 0.0 && outer > 2 {
                let _ = write!(out, "({})", numeral(*v));
            } else {
                out.push_str(&numeral(*v));
            }
        }
        E::Var(i) => out.push_str(&names[*i]),
        E::Un(Unop::Neg, a) => {
            let wrap = outer > 2;
            out.push_str(if wrap { "(-" } else { "-" });
            written(a, names, 3, out);
            if wrap {
                out.push(')');
            }
        }
        E::Un(op, a) => {
            let _ = write!(out, "{}(", op.name());
            written(a, names, 0, out);
            out.push(')');
        }
        E::Bin(op @ (Binop::Min | Binop::Max), a, b) => {
            out.push_str(if *op == Binop::Min { "min(" } else { "max(" });
            written(a, names, 0, out);
            out.push_str(", ");
            written(b, names, 0, out);
            out.push(')');
        }
        E::Bin(op, a, b) => {
            let own = strength(*op);
            let wrap = own < outer;
            if wrap {
                out.push('(');
            }
            // A power of a power keeps its brackets too.
            written(a, names, own + u8::from(*op == Binop::Pow), out);
            let sign = match op {
                Binop::Add => " + ",
                Binop::Sub => " - ",
                Binop::Mul => " * ",
                Binop::Div => " / ",
                _ => "^",
            };
            out.push_str(sign);
            // What follows a minus or a division sign keeps its brackets.
            written(b, names, own + 1, out);
            if wrap {
                out.push(')');
            }
        }
    }
}

impl Solver {
    /// The side of a comparison as text: a number where it is one, with how it comes about where that is more.
    pub(crate) fn side(&self, e: &Expr, names: &[String]) -> String {
        let simpler = tidy(e);
        let e = &*simpler;
        let mut used = Vec::new();
        inputs_of(e, &mut used);
        let mut form = String::new();
        written(e, names, 0, &mut form);
        if !used.is_empty() || matches!(e, E::Num(_)) {
            return form;
        }
        if let Some(short) = exact(e).as_ref().and_then(decimal) {
            return short;
        }
        let Some(value) = self.over(e) else {
            return form;
        };
        let about: f64 = format!("{:.8e}", value.midpoint())
            .parse()
            .unwrap_or_else(|_| value.midpoint());
        format!("{form} (about {})", numeral(about))
    }

    /// The comparisons of a conjunction of linear ones, as Lean writes them.
    pub(crate) fn atoms(c: &Condition, names: &[String]) -> Option<Vec<String>> {
        match c {
            Condition::Is(left, cmp, right) => {
                let (left, right) = (tidy(left), tidy(right));
                if !(is_linear(&left) && is_linear(&right)) {
                    return None;
                }
                // A side that is a number with a short decimal is said as that.
                let side = |e: &Expr| {
                    let short = exact(e).as_ref().and_then(decimal);
                    short.unwrap_or_else(|| {
                        let mut out = String::new();
                        written(e, names, 0, &mut out);
                        out
                    })
                };
                let sign = match cmp.sign() {
                    "<=" => "≤",
                    ">=" => "≥",
                    other => other,
                };
                Some(vec![format!("{} {sign} {}", side(&left), side(&right))])
            }
            Condition::All(inner) => {
                let all: Option<Vec<_>> = inner.iter().map(|c| Self::atoms(c, names)).collect();
                all.map(|a| a.concat())
            }
            Condition::Known(_) | Condition::Any(_) => None,
        }
    }

    pub(crate) fn text(&self, c: &Condition, names: &[String], inside_and: bool) -> String {
        match c {
            Condition::Known(v) => v.to_string(),
            Condition::Is(left, cmp, right) => format!(
                "{} {} {}",
                self.side(left, names),
                cmp.sign(),
                self.side(right, names)
            ),
            Condition::All(inner) => {
                let parts = inner.iter().map(|c| self.text(c, names, true));
                parts.collect::<Vec<_>>().join(" and ")
            }
            Condition::Any(inner) => {
                let parts = inner.iter().map(|c| self.text(c, names, false));
                let all = parts.collect::<Vec<_>>().join(" or ");
                if inside_and { format!("({all})") } else { all }
            }
        }
    }
}
