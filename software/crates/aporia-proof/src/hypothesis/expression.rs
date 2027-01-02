//! The expression of the inputs that is solved, and what is done to it before solving.

use aporia_ir::{Binop, Id, InstrKind, Lit, Model, NumType, Operand, Unop};
use std::collections::HashMap;
use std::rc::Rc;

/// An expression of the inputs. The number after the last input stands for a part that is solved on its own.
#[derive(Debug, PartialEq)]
pub(super) enum E {
    Num(f64),
    Var(usize),
    Un(Unop, Rc<E>),
    Bin(Binop, Rc<E>, Rc<E>),
}

pub(super) type Expr = Rc<E>;

pub(super) fn num(v: f64) -> Expr {
    Rc::new(E::Num(v))
}

pub(super) fn un(op: Unop, a: Expr) -> Expr {
    Rc::new(E::Un(op, a))
}

pub(super) fn bin(op: Binop, a: Expr, b: Expr) -> Expr {
    Rc::new(E::Bin(op, a, b))
}

pub(super) fn is(e: &Expr, v: f64) -> bool {
    matches!(**e, E::Num(n) if n == v)
}

// The four operations, without the noughts and ones that solving would leave behind.

pub(super) fn neg(a: Expr) -> Expr {
    match &*a {
        E::Num(v) => num(-v),
        E::Un(Unop::Neg, inner) => inner.clone(),
        _ => un(Unop::Neg, a),
    }
}

pub(super) fn add(a: Expr, b: Expr) -> Expr {
    if is(&a, 0.0) {
        b
    } else if is(&b, 0.0) {
        a
    } else {
        bin(Binop::Add, a, b)
    }
}

pub(super) fn sub(a: Expr, b: Expr) -> Expr {
    if is(&b, 0.0) {
        a
    } else if is(&a, 0.0) {
        neg(b)
    } else {
        match &*b {
            E::Un(Unop::Neg, inner) => add(a, inner.clone()),
            _ => bin(Binop::Sub, a, b),
        }
    }
}

pub(super) fn mul(a: Expr, b: Expr) -> Expr {
    if is(&a, 1.0) {
        b
    } else if is(&b, 1.0) {
        a
    } else if is(&a, 0.0) || is(&b, 0.0) {
        num(0.0)
    } else {
        bin(Binop::Mul, a, b)
    }
}

pub(super) fn div(a: Expr, b: Expr) -> Expr {
    if is(&b, 1.0) || is(&a, 0.0) {
        a
    } else {
        bin(Binop::Div, a, b)
    }
}

pub(super) fn has(e: &E, x: usize) -> bool {
    match e {
        E::Num(_) => false,
        E::Var(v) => *v == x,
        E::Un(_, a) => has(a, x),
        E::Bin(_, a, b) => has(a, x) || has(b, x),
    }
}

pub(super) fn inputs_of(e: &E, out: &mut Vec<usize>) {
    match e {
        E::Num(_) => {}
        E::Var(v) => {
            if !out.contains(v) {
                out.push(*v);
            }
        }
        E::Un(_, a) => inputs_of(a, out),
        E::Bin(_, a, b) => {
            inputs_of(a, out);
            inputs_of(b, out);
        }
    }
}

/// The expression of an operand, or `None` where it is not one of inputs and numbers: a loop, a state, a value
/// from outside.
pub(super) fn expression(
    model: &Model,
    o: &Operand,
    known: &mut HashMap<Id, Expr>,
) -> Option<Expr> {
    Some(match o {
        Operand::Param(p) => Rc::new(E::Var(*p as usize)),
        Operand::Lit(Lit::F64(v)) => num(*v),
        Operand::Lit(Lit::I64(v)) if v.unsigned_abs() <= 1 << 53 => num(*v as f64),
        Operand::Lit(_) | Operand::Slot(_) => return None,
        Operand::Node(id) => {
            if let Some(e) = known.get(id) {
                return Some(e.clone());
            }
            let e = match &model.instrs[*id as usize].kind {
                InstrKind::Bin { op, a, b }
                    if matches!(
                        op,
                        Binop::Add
                            | Binop::Sub
                            | Binop::Mul
                            | Binop::Div
                            | Binop::Pow
                            | Binop::Min
                            | Binop::Max
                    ) =>
                {
                    bin(
                        *op,
                        expression(model, a, known)?,
                        expression(model, b, known)?,
                    )
                }
                InstrKind::Un { op, a } => match op {
                    Unop::Cast(NumType::F64) => expression(model, a, known)?,
                    Unop::Neg
                    | Unop::Abs
                    | Unop::Sqrt
                    | Unop::Cbrt
                    | Unop::Exp
                    | Unop::Ln
                    | Unop::Log2
                    | Unop::Log10
                    | Unop::Sin
                    | Unop::Cos
                    | Unop::Tan
                    | Unop::Asin
                    | Unop::Acos
                    | Unop::Atan
                    | Unop::Sinh
                    | Unop::Cosh
                    | Unop::Tanh => un(*op, expression(model, a, known)?),
                    _ => return None,
                },
                _ => return None,
            };
            // A tree that is shared is walked once for each use: what grows too large is left.
            if size(&e, 4000) == 0 {
                return None;
            }
            known.insert(*id, e.clone());
            e
        }
    })
}

/// What is left of `limit` after the nodes of the tree, and zero if that is not enough.
pub(super) fn size(e: &E, limit: usize) -> usize {
    if limit == 0 {
        return 0;
    }
    match e {
        E::Num(_) | E::Var(_) => limit - 1,
        E::Un(_, a) => size(a, limit - 1),
        E::Bin(_, a, b) => size(b, size(a, limit - 1)),
    }
}

/// The coefficients of `1`, `x` and `x^2`, none of which contains `x`, if `e` is such a polynomial in `x`.
pub(super) fn polynomial(e: &Expr, x: usize) -> Option<[Expr; 3]> {
    let zero = || num(0.0);
    if !has(e, x) {
        return Some([e.clone(), zero(), zero()]);
    }
    Some(match &**e {
        E::Var(_) => [zero(), num(1.0), zero()],
        E::Un(Unop::Neg, a) => polynomial(a, x)?.map(neg),
        E::Bin(op @ (Binop::Add | Binop::Sub), a, b) => {
            let ([a0, a1, a2], [b0, b1, b2]) = (polynomial(a, x)?, polynomial(b, x)?);
            let with = if *op == Binop::Add { add } else { sub };
            [with(a0, b0), with(a1, b1), with(a2, b2)]
        }
        E::Bin(Binop::Mul, a, b) => product(&polynomial(a, x)?, &polynomial(b, x)?)?,
        E::Bin(Binop::Div, a, b) if !has(b, x) => polynomial(a, x)?.map(|c| div(c, b.clone())),
        E::Bin(Binop::Pow, a, b) if is(b, 2.0) => {
            let of = polynomial(a, x)?;
            product(&of, &of)?
        }
        _ => return None,
    })
}

pub(super) fn product(a: &[Expr; 3], b: &[Expr; 3]) -> Option<[Expr; 3]> {
    let degree = |p: &[Expr; 3]| (0..3).rev().find(|&i| !is(&p[i], 0.0)).unwrap_or(0);
    if degree(a) + degree(b) > 2 {
        return None;
    }
    let term = |i: usize, j: usize| mul(a[i].clone(), b[j].clone());
    Some([
        term(0, 0),
        add(term(0, 1), term(1, 0)),
        add(add(term(0, 2), term(1, 1)), term(2, 0)),
    ])
}

/// `e` as one numerator over factors that contain `x`. What is divided out of both goes into `cancelled`.
pub(super) fn fraction(e: &Expr, x: usize, cancelled: &mut Vec<Expr>) -> (Expr, Vec<Expr>) {
    if !has(e, x) {
        return (e.clone(), Vec::new());
    }
    let cancel = |n: Expr, below: &mut Vec<Expr>, cancelled: &mut Vec<Expr>| match below
        .iter()
        .position(|f| *f == n)
    {
        Some(at) => {
            cancelled.push(below.remove(at));
            num(1.0)
        }
        None => n,
    };
    let all = |factors: &[Expr]| factors.iter().cloned().fold(num(1.0), mul);
    // Those of `a` that `b` has not, counting each as often as it occurs.
    let missing = |a: &[Expr], b: &[Expr]| {
        let mut left = b.to_vec();
        let mut out = Vec::new();
        for factor in a {
            match left.iter().position(|f| f == factor) {
                Some(at) => {
                    left.remove(at);
                }
                None => out.push(factor.clone()),
            }
        }
        out
    };
    match &**e {
        E::Un(Unop::Neg, a) => {
            let (n, below) = fraction(a, x, cancelled);
            (neg(n), below)
        }
        E::Bin(op @ (Binop::Add | Binop::Sub), a, b) => {
            let (na, mut below) = fraction(a, x, cancelled);
            let (nb, other) = fraction(b, x, cancelled);
            let (for_a, for_b) = (missing(&other, &below), missing(&below, &other));
            let with = if *op == Binop::Add { add } else { sub };
            let n = with(mul(na, all(&for_a)), mul(nb, all(&for_b)));
            below.extend(for_a);
            (n, below)
        }
        E::Bin(Binop::Mul, a, b) => {
            let (na, mut below) = fraction(a, x, cancelled);
            let (nb, other) = fraction(b, x, cancelled);
            below.extend(other);
            let na = cancel(na, &mut below, cancelled);
            let nb = cancel(nb, &mut below, cancelled);
            (mul(na, nb), below)
        }
        E::Bin(Binop::Div, a, b) => {
            let (na, mut below) = fraction(a, x, cancelled);
            if !has(b, x) {
                return (div(na, b.clone()), below);
            }
            let (nb, other) = fraction(b, x, cancelled);
            below.push(nb);
            (mul(na, all(&other)), below)
        }
        _ => (e.clone(), Vec::new()),
    }
}

/// Every part of `e` that contains `x`, the larger ones first.
pub(super) fn parts_holding<'a>(e: &'a Expr, x: usize, out: &mut Vec<&'a Expr>) {
    if !has(e, x) {
        return;
    }
    out.push(e);
    match &**e {
        E::Num(_) | E::Var(_) => {}
        E::Un(_, a) => parts_holding(a, x, out),
        E::Bin(_, a, b) => {
            parts_holding(a, x, out);
            parts_holding(b, x, out);
        }
    }
}

pub(super) fn occurrences(e: &E, part: &E) -> usize {
    if e == part {
        return 1;
    }
    match e {
        E::Num(_) | E::Var(_) => 0,
        E::Un(_, a) => occurrences(a, part),
        E::Bin(_, a, b) => occurrences(a, part) + occurrences(b, part),
    }
}

pub(super) fn replace(e: &Expr, part: &E, with: &Expr) -> Expr {
    if **e == *part {
        return with.clone();
    }
    match &**e {
        E::Num(_) | E::Var(_) => e.clone(),
        E::Un(op, a) => un(*op, replace(a, part, with)),
        E::Bin(op, a, b) => bin(*op, replace(a, part, with), replace(b, part, with)),
    }
}
