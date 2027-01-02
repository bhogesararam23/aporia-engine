//! Solving a comparison for one input, by steps that are equivalences.

use super::expression::{
    E, Expr, add, bin, div, fraction, has, inputs_of, is, mul, neg, num, occurrences,
    parts_holding, polynomial, replace, sub, un,
};
use super::write::tidy;
use crate::interval::{Interval, Reading};
use crate::value::{Arithmetic, Defined, Value};
use aporia_ir::{Binop, Unop};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cmp {
    Lt,
    Le,
    Gt,
    Ge,
}

impl Cmp {
    /// With both sides multiplied by a negative number.
    pub(crate) fn turned(self) -> Self {
        match self {
            Self::Lt => Self::Gt,
            Self::Le => Self::Ge,
            Self::Gt => Self::Lt,
            Self::Ge => Self::Le,
        }
    }

    /// What is true exactly when this is not, for numbers that exist.
    pub(crate) fn opposite(self) -> Self {
        match self {
            Self::Lt => Self::Ge,
            Self::Le => Self::Gt,
            Self::Gt => Self::Le,
            Self::Ge => Self::Lt,
        }
    }

    pub(crate) fn below(self) -> bool {
        matches!(self, Self::Lt | Self::Le)
    }

    pub(crate) fn sign(self) -> &'static str {
        match self {
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
        }
    }

    /// `Some` when the comparison has this value for every number of `difference`, left minus right.
    pub(crate) fn on(self, difference: Interval) -> Option<bool> {
        let Interval { lo, hi } = difference;
        let (all, none) = match self {
            Self::Lt => (hi < 0.0, lo >= 0.0),
            Self::Le => (hi <= 0.0, lo > 0.0),
            Self::Gt => (lo > 0.0, hi <= 0.0),
            Self::Ge => (lo >= 0.0, hi < 0.0),
        };
        (all || none).then_some(all)
    }
}

#[derive(Debug)]
pub(crate) enum Condition {
    Known(bool),
    Is(Expr, Cmp, Expr),
    All(Vec<Condition>),
    Any(Vec<Condition>),
}

/// All of these, or any of them, with what is known taken out.
pub(crate) fn joined(all: bool, parts: Vec<Condition>) -> Condition {
    let mut out = Vec::new();
    for part in parts {
        match part {
            Condition::Known(v) if v == all => {}
            Condition::Known(v) => return Condition::Known(v),
            Condition::All(inner) if all => out.extend(inner),
            Condition::Any(inner) if !all => out.extend(inner),
            other => out.push(other),
        }
    }
    match out.len() {
        0 => Condition::Known(all),
        1 => out.swap_remove(0),
        _ if all => Condition::All(out),
        _ => Condition::Any(out),
    }
}

/// What is solved: the ranges of the variables.
pub(crate) struct Solver {
    /// The inputs, and after them the parts that are solved on their own.
    pub(crate) ranges: Vec<Interval>,
}

impl Solver {
    pub(crate) fn value(e: &E, sides: &[Interval], arithmetic: &mut Arithmetic) -> Value {
        match e {
            E::Num(v) => Value::of(Interval::point(*v)),
            E::Var(i) => Value::of(sides[*i]),
            E::Un(op, a) => {
                let a = Self::value(a, sides, arithmetic);
                arithmetic.unary(*op, a)
            }
            E::Bin(op, a, b) => {
                let a = Self::value(a, sides, arithmetic);
                let b = Self::value(b, sides, arithmetic);
                arithmetic.binary(*op, a, b)
            }
        }
    }

    /// An enclosure of what `e` takes over the whole domain, if it exists everywhere there.
    pub(crate) fn over(&self, e: &E) -> Option<Interval> {
        let mut used = Vec::new();
        inputs_of(e, &mut used);
        let pieces: u32 = match used.len() {
            1 => 128,
            2 => 24,
            3 => 8,
            _ => 1,
        };
        let total = pieces.pow(used.len().min(3) as u32);
        let mut arithmetic = Arithmetic::new(Reading::Exact);
        let mut out: Option<Interval> = None;
        let mut sides = self.ranges.clone();
        for number in 0..total {
            let mut left = number;
            for &i in used.iter().take(3) {
                let range = self.ranges[i];
                let (k, width) = (left % pieces, range.width() / f64::from(pieces));
                left /= pieces;
                if width.is_finite() && pieces > 1 {
                    let lo = if k == 0 {
                        range.lo
                    } else {
                        range.lo + width * f64::from(k)
                    };
                    let hi = if k + 1 == pieces {
                        range.hi
                    } else {
                        range.lo + width * f64::from(k + 1)
                    };
                    sides[i] = Interval::new(lo.min(hi), hi.max(lo));
                }
            }
            let value = Self::value(e, &sides, &mut arithmetic);
            if value.defined != Defined::Everywhere {
                return None;
            }
            out = Some(out.map_or(value.range, |o| o.hull(&value.range)));
        }
        out
    }

    pub(crate) fn positive(&self, e: &E) -> bool {
        self.over(e).is_some_and(|v| v.lo > 0.0)
    }

    pub(crate) fn negative(&self, e: &E) -> bool {
        self.over(e).is_some_and(|v| v.hi < 0.0)
    }

    pub(crate) fn not_negative(&self, e: &E) -> bool {
        self.over(e).is_some_and(|v| v.lo >= 0.0)
    }

    pub(crate) fn not_positive(&self, e: &E) -> bool {
        self.over(e).is_some_and(|v| v.hi <= 0.0)
    }

    /// `f cmp g` as a condition on the input `x`, which `g` does not contain.
    pub(crate) fn solve(
        &mut self,
        f: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        if depth > 40 {
            return None;
        }
        if !has(f, x) {
            return Some(self.atom(f.clone(), cmp, g.clone()));
        }
        let next = depth + 1;
        let stepped = match &**f {
            E::Var(_) => return Some(self.atom(f.clone(), cmp, g.clone())),
            E::Num(_) => None,
            E::Un(op, a) => self.one(*op, a, cmp, g, x, next),
            E::Bin(op, a, b) => self.two(*op, a, b, cmp, g, x, next),
        };
        stepped
            .or_else(|| self.linear(f, cmp, g, x))
            .or_else(|| self.quadratic(f, cmp, g, x))
            .or_else(|| self.over_one_denominator(f, cmp, g, x, next))
            .or_else(|| self.through_a_part(f, cmp, g, x, next))
    }

    /// An atom, decided where the domain decides it.
    pub(crate) fn atom(&self, left: Expr, cmp: Cmp, right: Expr) -> Condition {
        let known = match (&*left, self.over(&right)) {
            // The ends of a range are met exactly: no difference is rounded.
            (E::Var(i), Some(bound)) => {
                let range = self.ranges[*i];
                let (low, high) = (range.lo, range.hi);
                match cmp {
                    Cmp::Lt if high < bound.lo => Some(true),
                    Cmp::Lt if low >= bound.hi => Some(false),
                    Cmp::Le if high <= bound.lo => Some(true),
                    Cmp::Le if low > bound.hi => Some(false),
                    Cmp::Gt if low > bound.hi => Some(true),
                    Cmp::Gt if high <= bound.lo => Some(false),
                    Cmp::Ge if low >= bound.hi => Some(true),
                    Cmp::Ge if high < bound.lo => Some(false),
                    _ => None,
                }
            }
            _ => self
                .over(&sub(left.clone(), right.clone()))
                .and_then(|d| cmp.on(d)),
        };
        known.map_or(Condition::Is(left, cmp, right), Condition::Known)
    }

    /// Take a function of one value back.
    pub(crate) fn one(
        &mut self,
        op: Unop,
        a: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        let call = |op: Unop| un(op, g.clone());
        match op {
            Unop::Neg => self.solve(a, cmp.turned(), &neg(g.clone()), x, depth),
            Unop::Abs => {
                if self.not_negative(a) {
                    return self.solve(a, cmp, g, x, depth);
                }
                if self.not_positive(a) {
                    return self.solve(a, cmp.turned(), &neg(g.clone()), x, depth);
                }
                let one = self.solve(a, cmp, g, x, depth)?;
                let other = self.solve(a, cmp.turned(), &neg(g.clone()), x, depth)?;
                Some(joined(cmp.below(), vec![one, other]))
            }
            // Functions that rise everywhere they are defined.
            Unop::Ln => self.solve(a, cmp, &call(Unop::Exp), x, depth),
            Unop::Log2 => self.solve(a, cmp, &bin(Binop::Pow, num(2.0), g.clone()), x, depth),
            Unop::Log10 => self.solve(a, cmp, &bin(Binop::Pow, num(10.0), g.clone()), x, depth),
            Unop::Cbrt => self.solve(a, cmp, &bin(Binop::Pow, g.clone(), num(3.0)), x, depth),
            Unop::Exp => {
                if self.positive(g) {
                    self.solve(a, cmp, &call(Unop::Ln), x, depth)
                } else {
                    // An exponential is above every number that is not positive.
                    self.not_positive(g).then(|| Condition::Known(!cmp.below()))
                }
            }
            Unop::Sqrt => {
                if self.not_negative(g) {
                    let square = mul(g.clone(), g.clone());
                    self.solve(a, cmp, &square, x, depth)
                } else {
                    self.negative(g).then(|| Condition::Known(!cmp.below()))
                }
            }
            // Where an angle stays on one slope of the wave.
            Unop::Sin | Unop::Cos | Unop::Tan => {
                let angle = self.over(a)?;
                let quarter = std::f64::consts::FRAC_PI_2;
                let inside = match op {
                    Unop::Cos => angle.lo >= 0.0 && angle.hi <= 2.0 * quarter,
                    _ => angle.lo > -quarter && angle.hi < quarter,
                };
                let level = self.over(g)?;
                if !inside || (op != Unop::Tan && !(level.lo > -1.0 && level.hi < 1.0)) {
                    return None;
                }
                let (back, cmp) = match op {
                    Unop::Sin => (Unop::Asin, cmp),
                    Unop::Cos => (Unop::Acos, cmp.turned()),
                    _ => (Unop::Atan, cmp),
                };
                self.solve(a, cmp, &call(back), x, depth)
            }
            Unop::Atan => {
                let level = self.over(g)?;
                let quarter = std::f64::consts::FRAC_PI_2;
                (level.lo > -quarter && level.hi < quarter)
                    .then_some(())
                    .and_then(|()| self.solve(a, cmp, &call(Unop::Tan), x, depth))
            }
            _ => None,
        }
    }

    /// Take a sum, difference, product, quotient, power, minimum or maximum apart.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn two(
        &mut self,
        op: Binop,
        a: &Expr,
        b: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        let (in_a, in_b) = (has(a, x), has(b, x));
        match op {
            Binop::Add if !in_b => self.solve(a, cmp, &sub(g.clone(), b.clone()), x, depth),
            Binop::Add if !in_a => self.solve(b, cmp, &sub(g.clone(), a.clone()), x, depth),
            Binop::Sub if !in_b => self.solve(a, cmp, &add(g.clone(), b.clone()), x, depth),
            Binop::Sub if !in_a => {
                self.solve(b, cmp.turned(), &sub(a.clone(), g.clone()), x, depth)
            }
            Binop::Mul if !(in_a && in_b) => {
                let (inner, factor) = if in_a { (a, b) } else { (b, a) };
                let cmp = if self.positive(factor) {
                    cmp
                } else if self.negative(factor) {
                    cmp.turned()
                } else {
                    return None;
                };
                self.solve(inner, cmp, &div(g.clone(), factor.clone()), x, depth)
            }
            // A factor whose sign is known can be left out of a comparison with zero.
            Binop::Mul if is(g, 0.0) => {
                for (factor, other) in [(a, b), (b, a)] {
                    if self.positive(factor) {
                        return self.solve(other, cmp, g, x, depth);
                    }
                    if self.negative(factor) {
                        return self.solve(other, cmp.turned(), g, x, depth);
                    }
                }
                None
            }
            Binop::Div => self.quotient(a, b, cmp, g, x, depth),
            Binop::Pow => self.power(a, b, cmp, g, x, depth),
            Binop::Min | Binop::Max => {
                let one = self.solve(a, cmp, g, x, depth)?;
                let other = self.solve(b, cmp, g, x, depth)?;
                // The smaller is below when either is, and above when both are.
                let all = (op == Binop::Min) != cmp.below();
                Some(joined(all, vec![one, other]))
            }
            _ => None,
        }
    }

    /// A quotient with the input above the line only.
    pub(crate) fn quotient(
        &mut self,
        a: &Expr,
        b: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        if has(b, x) {
            return None;
        }
        let cmp = if self.positive(b) {
            cmp
        } else if self.negative(b) {
            cmp.turned()
        } else {
            return None;
        };
        self.solve(a, cmp, &mul(g.clone(), b.clone()), x, depth)
    }

    /// Several fractions with the input below the line: multiplied out by what they share.
    pub(crate) fn over_one_denominator(
        &mut self,
        f: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        let difference = sub(f.clone(), g.clone());
        let mut cancelled = Vec::new();
        let (numerator, below) = fraction(&difference, x, &mut cancelled);
        if numerator == difference {
            return None;
        }
        // What was cancelled must not be zero; what is multiplied by must have one sign.
        if !cancelled
            .iter()
            .all(|c| self.positive(c) || self.negative(c))
        {
            return None;
        }
        let mut cmp = cmp;
        for factor in &below {
            if self.negative(factor) {
                cmp = cmp.turned();
            } else if !self.positive(factor) {
                return None;
            }
        }
        self.solve(&numerator, cmp, &num(0.0), x, depth)
    }

    pub(crate) fn power(
        &mut self,
        a: &Expr,
        b: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        if has(a, x) && !has(b, x) {
            let exponent = self.over(b)?;
            if !exponent.is_point() || exponent.lo == 0.0 {
                return None;
            }
            let k = exponent.lo;
            let root = if k == 2.0 {
                un(Unop::Sqrt, g.clone())
            } else if k == 3.0 {
                un(Unop::Cbrt, g.clone())
            } else {
                bin(Binop::Pow, g.clone(), div(num(1.0), b.clone()))
            };
            if self.not_negative(a) && k > 0.0 {
                return if self.not_negative(g) {
                    self.solve(a, cmp, &root, x, depth)
                } else {
                    self.negative(g).then(|| Condition::Known(!cmp.below()))
                };
            }
            if self.positive(a) && self.positive(g) {
                return self.solve(a, cmp.turned(), &root, x, depth);
            }
            // An even power of a number of either sign is that of its size.
            if k > 0.0 && k % 2.0 == 0.0 && self.not_negative(g) {
                return self.one(Unop::Abs, a, cmp, &root, x, depth);
            }
            // An odd power rises everywhere.
            if k > 0.0 && k % 2.0 == 1.0 && (k == 3.0 || self.not_negative(g)) {
                return self.solve(a, cmp, &root, x, depth);
            }
            return None;
        }
        if has(b, x) && !has(a, x) {
            let base = self.over(a)?;
            if !(base.lo > 0.0 && (base.lo > 1.0 || base.hi < 1.0)) {
                return None;
            }
            if !self.positive(g) {
                return self.not_positive(g).then(|| Condition::Known(!cmp.below()));
            }
            let logarithm = if is(a, 10.0) {
                un(Unop::Log10, g.clone())
            } else if is(a, 2.0) {
                un(Unop::Log2, g.clone())
            } else {
                div(un(Unop::Ln, g.clone()), un(Unop::Ln, a.clone()))
            };
            let cmp = if base.lo > 1.0 { cmp } else { cmp.turned() };
            return self.solve(b, cmp, &logarithm, x, depth);
        }
        None
    }

    /// An input that occurs more than once, but only to the first power.
    pub(crate) fn linear(&mut self, f: &Expr, cmp: Cmp, g: &Expr, x: usize) -> Option<Condition> {
        let [rest, slope, square] = polynomial(f, x)?;
        if !is(&square, 0.0) {
            return None;
        }
        let cmp = if self.positive(&slope) {
            cmp
        } else if self.negative(&slope) {
            cmp.turned()
        } else {
            return None;
        };
        let bound = div(sub(g.clone(), rest), slope);
        Some(self.atom(Rc::new(E::Var(x)), cmp, bound))
    }

    /// `a x^2 + b x + c` against zero, by the two roots, where there are always two.
    pub(crate) fn quadratic(
        &mut self,
        f: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
    ) -> Option<Condition> {
        let [rest, slope, square] = polynomial(f, x)?;
        let (mut a, mut b, mut c) = (square, slope, sub(rest, g.clone()));
        let mut cmp = cmp;
        if self.negative(&a) {
            (a, b, c) = (neg(a), neg(b), neg(c));
            cmp = cmp.turned();
        } else if !self.positive(&a) {
            return None;
        }
        let (lower, upper) = self.roots(a, b, c)?;
        let x = Rc::new(E::Var(x));
        Some(if cmp.below() {
            let under = self.atom(x.clone(), cmp, upper);
            joined(true, vec![under, self.atom(x, cmp.turned(), lower)])
        } else {
            let under = self.atom(x.clone(), cmp.turned(), lower);
            joined(false, vec![under, self.atom(x, cmp, upper)])
        })
    }

    /// The two roots of `a x^2 + b x + c` for `a > 0`, the smaller first, where there are always two.
    pub(crate) fn roots(&self, a: Expr, b: Expr, c: Expr) -> Option<(Expr, Expr)> {
        // With no constant term they are zero and `-b / a`, and no square root is needed.
        if is(&c, 0.0) {
            let other = div(neg(b.clone()), a.clone());
            if self.not_positive(&b) {
                return Some((num(0.0), other));
            }
            if self.not_negative(&b) {
                return Some((other, num(0.0)));
            }
        }
        let discriminant = sub(mul(b.clone(), b.clone()), mul(mul(num(4.0), a.clone()), c));
        if !self.not_negative(&tidy(&discriminant)) {
            return None;
        }
        let root = un(Unop::Sqrt, discriminant);
        let twice = mul(num(2.0), a);
        let upper = div(add(neg(b.clone()), root.clone()), twice.clone());
        Some((div(sub(neg(b), root), twice), upper))
    }

    /// Where every occurrence of the input is inside the same part: solve for the part, and then for the input.
    pub(crate) fn through_a_part(
        &mut self,
        f: &Expr,
        cmp: Cmp,
        g: &Expr,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        let mut inside = Vec::new();
        parts_holding(f, x, &mut inside);
        // The largest part first that occurs as often as the input does.
        let all = occurrences(f, &E::Var(x));
        let part = inside.into_iter().find(|p| {
            !matches!(***p, E::Var(_))
                && *p != f
                && occurrences(f, p) * occurrences(p, &E::Var(x)) == all
                && occurrences(f, p) > 1
        })?;
        let range = self.over(part)?;
        let stand_in = self.ranges.len();
        self.ranges.push(range);
        let replaced = replace(f, part, &Rc::new(E::Var(stand_in)));
        let outer = self.solve(&replaced, cmp, g, stand_in, depth);
        let out = outer.and_then(|c| self.put_back(c, part, stand_in, x, depth));
        self.ranges.pop();
        out
    }

    /// Conditions on the stand-in, as conditions on the input.
    pub(crate) fn put_back(
        &mut self,
        c: Condition,
        part: &Expr,
        stand_in: usize,
        x: usize,
        depth: u32,
    ) -> Option<Condition> {
        Some(match c {
            Condition::Known(v) => Condition::Known(v),
            Condition::Is(left, cmp, right) => {
                if !matches!(*left, E::Var(v) if v == stand_in) || has(&right, stand_in) {
                    return None;
                }
                self.solve(part, cmp, &right, x, depth)?
            }
            Condition::All(inner) => joined(
                true,
                inner
                    .into_iter()
                    .map(|c| self.put_back(c, part, stand_in, x, depth))
                    .collect::<Option<_>>()?,
            ),
            Condition::Any(inner) => joined(
                false,
                inner
                    .into_iter()
                    .map(|c| self.put_back(c, part, stand_in, x, depth))
                    .collect::<Option<_>>()?,
            ),
        })
    }
}

impl Solver {
    /// Whether the condition is true at a point, or `None` too close to its border to tell.
    pub(crate) fn at(c: &Condition, point: &[Interval]) -> Option<bool> {
        match c {
            Condition::Known(v) => Some(*v),
            Condition::Is(left, cmp, right) => {
                let difference = sub(left.clone(), right.clone());
                let mut arithmetic = Arithmetic::new(Reading::Exact);
                let value = Self::value(&difference, point, &mut arithmetic);
                (value.defined == Defined::Everywhere)
                    .then(|| cmp.on(value.range))
                    .flatten()
            }
            Condition::All(inner) => {
                let parts: Vec<_> = inner.iter().map(|c| Self::at(c, point)).collect();
                if parts.contains(&Some(false)) {
                    Some(false)
                } else {
                    parts.iter().all(|p| *p == Some(true)).then_some(true)
                }
            }
            Condition::Any(inner) => {
                let parts: Vec<_> = inner.iter().map(|c| Self::at(c, point)).collect();
                if parts.contains(&Some(true)) {
                    Some(true)
                } else {
                    parts.iter().all(|p| *p == Some(false)).then_some(false)
                }
            }
        }
    }
}
