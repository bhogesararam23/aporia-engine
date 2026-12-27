//! One value of a program over a whole box of inputs.

use crate::elementary as f;
use crate::exact::{Rational, with_budget};
use crate::interval::{Interval, LIBRARY_ULPS, Reading};
use aporia_ir::{Binop, Builtin, Unop};

/// Whether the value exists for the inputs of the box.
///
/// In [`Reading::Exact`] "does not exist" means that the expression has no real value there, such as
/// the logarithm of a negative number. In [`Reading::Computed`] it means NaN; an infinity is a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Defined {
    Everywhere,
    /// For some inputs of the box it may not exist.
    Unknown,
    Nowhere,
}

impl Defined {
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Nowhere, _) | (_, Self::Nowhere) => Self::Nowhere,
            (Self::Everywhere, Self::Everywhere) => Self::Everywhere,
            _ => Self::Unknown,
        }
    }
}

/// An enclosure of every value the expression takes on the box, and whether it always takes one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Value {
    pub range: Interval,
    pub defined: Defined,
}

impl Value {
    /// Nothing is known: any number, or none.
    pub const ANY: Self = Self {
        range: Interval::WHOLE,
        defined: Defined::Unknown,
    };

    #[must_use]
    pub const fn of(range: Interval) -> Self {
        Self {
            range,
            defined: Defined::Everywhere,
        }
    }

    #[must_use]
    pub const fn point(v: f64) -> Self {
        if v.is_nan() {
            return Self {
                range: Interval::WHOLE,
                defined: Defined::Nowhere,
            };
        }
        Self::of(Interval::point(v))
    }

    fn truth(yes: bool, no: bool) -> Self {
        Self::of(match (yes, no) {
            (true, _) => Interval::ONE,
            (_, true) => Interval::ZERO,
            _ => Interval::new(0.0, 1.0),
        })
    }

    /// The one or the other.
    #[must_use]
    pub fn either(a: Self, b: Self) -> Self {
        let defined = if a.defined == b.defined {
            a.defined
        } else {
            Defined::Unknown
        };
        Self::with(a.range.hull(&b.range), defined)
    }

    fn unless(mut self, trouble: bool) -> Self {
        if trouble && self.defined == Defined::Everywhere {
            self.defined = Defined::Unknown;
        }
        self
    }

    fn with(range: Interval, defined: Defined) -> Self {
        Self { range, defined }
    }

    fn has_infinity(&self) -> bool {
        !self.range.is_bounded()
    }
}

/// Arithmetic in one reading. It remembers whether the error of a library function had to be assumed.
#[derive(Debug)]
pub struct Arithmetic {
    pub reading: Reading,
    pub assumed_library: bool,
}

impl Arithmetic {
    #[must_use]
    pub fn new(reading: Reading) -> Self {
        Self {
            reading,
            assumed_library: false,
        }
    }

    fn computed(&self) -> bool {
        self.reading == Reading::Computed
    }

    pub fn binary(&mut self, op: Binop, a: Value, b: Value) -> Value {
        let both = a.defined.and(b.defined);
        let (x, y) = (a.range, b.range);
        // An infinity is a number to the machine, and some operations on it are not.
        let infinite = self.computed() && (a.has_infinity() || b.has_infinity());
        if infinite && x.is_point() && y.is_point() && both == Defined::Everywhere {
            // Infinity minus infinity, over infinity or times zero is certainly no number.
            let result = match op {
                Binop::Add => x.lo + y.lo,
                Binop::Sub => x.lo - y.lo,
                Binop::Mul => x.lo * y.lo,
                Binop::Div => x.lo / y.lo,
                _ => 0.0,
            };
            if result.is_nan() {
                return Value::with(Interval::WHOLE, Defined::Nowhere);
            }
        }
        match op {
            Binop::Add | Binop::Sub => {
                let y = if op == Binop::Sub { y.neg() } else { y };
                let opposite = (x.lo == f64::NEG_INFINITY && y.hi == f64::INFINITY)
                    || (x.hi == f64::INFINITY && y.lo == f64::NEG_INFINITY);
                Value::with(x.add(&y, self.reading), both).unless(infinite && opposite)
            }
            Binop::Mul => {
                let zero = x.contains(0.0) || y.contains(0.0);
                Value::with(x.mul(&y, self.reading), both).unless(infinite && zero)
            }
            Binop::Div => self.divide(a, b),
            Binop::Rem => self.remainder(x, y, both),
            Binop::Pow => self.power(a, b),
            Binop::Min | Binop::Max => self.extreme(op, a, b),
            _ => compare(op, a, b),
        }
    }

    fn divide(&self, a: Value, b: Value) -> Value {
        let both = a.defined.and(b.defined);
        if let Some(q) = a.range.div(&b.range, self.reading) {
            let two = self.computed() && a.has_infinity() && b.has_infinity();
            return Value::with(q, both).unless(two);
        }
        if self.computed() {
            // Division by zero is an infinity, whose sign hangs on the sign of the zero.
            return Value::with(Interval::WHOLE, both)
                .unless(a.range.contains(0.0) || a.has_infinity());
        }
        if b.range == Interval::ZERO {
            return Value::with(Interval::WHOLE, Defined::Nowhere);
        }
        Value::with(Interval::WHOLE, both).unless(true)
    }

    /// The remainder that is never negative, as the interpreter takes it.
    fn remainder(&self, x: Interval, y: Interval, both: Defined) -> Value {
        let most = y.magnitude();
        let mut range = Interval::new(0.0, most);
        if y.is_point() && most > 0.0 && x.is_bounded() {
            // The remainder of a division is exact in binary64, and only what is added to a negative
            // one can round. Between two multiples of the divisor it rises with the dividend.
            let of = |v: f64| match v % most {
                r if r < 0.0 => Interval::point(r).add(&Interval::point(most), self.reading),
                r => Interval::point(r),
            };
            let (first, last) = (of(x.lo), of(x.hi));
            let width = Interval::point(x.hi).sub(&Interval::point(x.lo), Reading::Exact);
            if x.is_point() || (width.hi < most && first.hi <= last.lo) {
                range = first.hull(&last);
            }
        }
        let out = Value::with(range, both);
        out.unless(y.contains(0.0) || !x.is_bounded() || !y.is_bounded())
    }

    fn extreme(&self, op: Binop, a: Value, b: Value) -> Value {
        let (x, y) = (a.range, b.range);
        let mut range = if op == Binop::Min {
            Interval::new(x.lo.min(y.lo), x.hi.min(y.hi))
        } else {
            Interval::new(x.lo.max(y.lo), x.hi.max(y.hi))
        };
        if !self.computed() {
            return Value::with(range, a.defined.and(b.defined));
        }
        // The machine's minimum of a number and a NaN is the number.
        if a.defined != Defined::Everywhere {
            range = range.hull(&y);
        }
        if b.defined != Defined::Everywhere {
            range = range.hull(&x);
        }
        let defined = match (a.defined, b.defined) {
            (Defined::Everywhere, _) | (_, Defined::Everywhere) => Defined::Everywhere,
            (Defined::Nowhere, Defined::Nowhere) => Defined::Nowhere,
            _ => Defined::Unknown,
        };
        Value::with(range, defined)
    }

    /// What a library function returns: the exact value, and as computed whatever lies near it.
    fn library(&mut self, exact: Interval) -> Interval {
        if !self.computed() {
            return exact;
        }
        self.assumed_library = true;
        let mut out = exact.widened(LIBRARY_ULPS);
        if exact.lo >= 0.0 {
            out.lo = out.lo.max(0.0);
        }
        if exact.hi <= 0.0 {
            out.hi = out.hi.min(0.0);
        }
        out
    }

    fn power(&mut self, a: Value, b: Value) -> Value {
        let both = a.defined.and(b.defined);
        let (x, y) = (a.range, b.range);
        let whole = y.is_point() && y.lo.fract() == 0.0 && y.lo.abs() <= 4096.0;
        if self.computed() && (both == Defined::Nowhere || !(x.is_bounded() && y.is_bounded())) {
            // To the machine NaN^0 is 1 and 1^NaN is 1, so not even "no value" is certain.
            return Value::ANY;
        }
        if whole {
            let n = y.lo.abs() as u32;
            let p = f::powi(x, n);
            if y.lo >= 0.0 {
                return Value::with(self.library(p), both);
            }
            if x.contains(0.0) {
                return Value::with(Interval::WHOLE, both).unless(true);
            }
            let inverse = Interval::ONE.div(&p, Reading::Exact);
            let inverse = inverse.unwrap_or(Interval::WHOLE);
            return Value::with(self.library(inverse), both).unless(p.contains(0.0));
        }
        if x.hi < 0.0 && y.is_point() && y.lo.fract() != 0.0 {
            return Value::with(Interval::WHOLE, Defined::Nowhere);
        }
        if x.lo < 0.0 || (x.lo == 0.0 && y.lo <= 0.0) {
            return Value::with(Interval::WHOLE, both).unless(true);
        }
        // a^b = exp(b ln a), and 0^b = 0 for a positive b.
        let logarithm = f::ln(x);
        let exponent = if x.lo == 0.0 {
            Interval::new(
                f64::NEG_INFINITY,
                Interval::point(logarithm.hi).mul(&y, Reading::Exact).hi,
            )
        } else {
            logarithm.mul(&y, Reading::Exact)
        };
        let p = f::exp(exponent);
        Value::with(self.library(p), both)
    }

    pub fn unary(&mut self, op: Unop, a: Value) -> Value {
        let x = a.range;
        let r = self.reading;
        let same = |range| Value::with(range, a.defined);
        match op {
            Unop::Neg => same(x.neg()),
            Unop::Abs => same(x.abs()),
            Unop::Sqrt => Self::on_domain(a, 0.0, f64::INFINITY, |x| x.sqrt(r)),
            Unop::Floor => same(x.monotone(f64::floor)),
            Unop::Ceil => same(x.monotone(f64::ceil)),
            Unop::Round => same(x.monotone(f64::round)),
            Unop::Trunc => same(x.monotone(f64::trunc)),
            Unop::Not => {
                let t = truth_of(a);
                Value::truth(t == Some(false), t == Some(true))
            }
            Unop::IsFinite => {
                let f = is_finite(a, r);
                Value::truth(f == Some(true), f == Some(false))
            }
            Unop::Cast(_) => Value::ANY,
            Unop::Exp => {
                let mut range = self.library(f::exp(x));
                if self.computed() {
                    // Far enough out, the machine's answer is infinity and not a large number.
                    range.lo = if x.lo > f::EXP_OVERFLOW {
                        f64::INFINITY
                    } else {
                        range.lo.max(0.0)
                    };
                }
                same(range)
            }
            Unop::Sin | Unop::Cos | Unop::Tan => self.periodic(op, a),
            Unop::Ln | Unop::Log2 | Unop::Log10 => self.logarithm(op, a),
            Unop::Asin => self.through_library(a, -1.0, 1.0, f::asin),
            Unop::Acos => self.through_library(a, -1.0, 1.0, f::acos),
            Unop::Cbrt => same(self.library(f::cbrt(x))),
            Unop::Atan => same(self.library(f::atan(x))),
            Unop::Sinh => same(self.library(f::sinh(x))),
            Unop::Cosh => same(self.library(f::cosh(x))),
            Unop::Tanh => same(self.library(f::tanh(x))),
        }
    }

    fn periodic(&mut self, op: Unop, a: Value) -> Value {
        let trouble = self.computed() && a.has_infinity();
        let range = match op {
            Unop::Sin => Some(f::sin(a.range)),
            Unop::Cos => Some(f::cos(a.range)),
            _ => f::tan(a.range),
        };
        match range {
            Some(range) => Value::with(self.library(range), a.defined).unless(trouble),
            // No binary64 number is a pole of the tangent, but some lie close to one.
            None => Value::with(Interval::WHOLE, a.defined).unless(!self.computed() || trouble),
        }
    }

    fn logarithm(&mut self, op: Unop, a: Value) -> Value {
        let base = move |x: Interval| match op {
            Unop::Ln => f::ln(x),
            Unop::Log2 => f::log(x, 2.0),
            _ => f::log(x, 10.0),
        };
        if self.computed() {
            // Of zero it is minus infinity, which is a value.
            return self.through_library(a, 0.0, f64::INFINITY, base);
        }
        let out = Self::on_domain(a, 0.0, f64::INFINITY, base);
        if a.range.hi == 0.0 {
            return Value::with(Interval::WHOLE, Defined::Nowhere);
        }
        out.unless(a.range.lo <= 0.0)
    }

    fn through_library(
        &mut self,
        a: Value,
        lo: f64,
        hi: f64,
        g: impl Fn(Interval) -> Interval,
    ) -> Value {
        let mut out = Self::on_domain(a, lo, hi, g);
        out.range = self.library(out.range);
        out
    }

    /// Apply a function that has values only between `lo` and `hi`.
    fn on_domain(a: Value, lo: f64, hi: f64, g: impl Fn(Interval) -> Interval) -> Value {
        let x = a.range;
        if x.hi < lo || x.lo > hi {
            return Value::with(Interval::WHOLE, Defined::Nowhere);
        }
        let inside = Interval::new(x.lo.max(lo), x.hi.min(hi));
        Value::with(g(inside), a.defined).unless(x.lo < lo || x.hi > hi)
    }

    pub fn call(&mut self, builtin: Builtin, args: &[Value]) -> Value {
        match (builtin, args) {
            // The machine's hypot of an infinity and a NaN is infinity.
            (Builtin::Hypot, [a, b])
                if self.computed() && a.defined.and(b.defined) == Defined::Nowhere =>
            {
                Value::ANY
            }
            (Builtin::Hypot, [a, b]) => {
                let e = Reading::Exact;
                let r = a.range.square(e).add(&b.range.square(e), e).sqrt(e);
                Value::with(self.library(r), a.defined.and(b.defined))
                    .unless(a.has_infinity() || b.has_infinity())
            }
            (Builtin::Atan2, [y, x]) => self.direction(*y, *x),
            (Builtin::Fma, [a, b, c]) if self.computed() => {
                // One rounding instead of two: the exact result, and the neighbours it rounds to.
                let e = Reading::Exact;
                let r = a.range.mul(&b.range, e).add(&c.range, e).widened(1);
                let trouble = a.has_infinity() || b.has_infinity() || c.has_infinity();
                Value::with(r, a.defined.and(b.defined).and(c.defined)).unless(trouble)
            }
            (Builtin::Fma, [a, b, c]) => {
                let p = self.binary(Binop::Mul, *a, *b);
                self.binary(Binop::Add, p, *c)
            }
            (Builtin::Clamp, [x, lo, hi]) => {
                let low = self.binary(Binop::Max, *x, *lo);
                let out = self.binary(Binop::Min, low, *hi);
                let all = x.defined.and(lo.defined).and(hi.defined);
                Value::with(out.range, all).unless(lo.range.hi > hi.range.lo)
            }
            (Builtin::Lerp, [a, b, t]) => {
                let span = self.binary(Binop::Sub, *b, *a);
                let part = self.binary(Binop::Mul, span, *t);
                self.binary(Binop::Add, *a, part)
            }
            (Builtin::ModPow, [a, n, m]) => {
                // Between 0 and the largest modulus. The exact number is found where numbers of any
                // size are calculated with.
                let all = a.defined.and(n.defined).and(m.defined);
                let known = [a.range, n.range, m.range];
                if all == Defined::Everywhere && known.iter().all(Interval::is_point) {
                    let [a, n, m] =
                        known.map(|r| Rational::of(r.lo).unwrap_or_else(Rational::zero));
                    let rest = with_budget(100_000, || a.power_modulo(&n, &m)).0;
                    if let Some(rest) = rest {
                        return Value::of(rest.enclosed());
                    }
                }
                let exists = n.range.lo >= 0.0 && m.range.lo >= 1.0 && m.range.is_bounded();
                Value::with(Interval::new(0.0, m.range.magnitude()), all).unless(!exists)
            }
            (Builtin::Select, [condition, a, b]) => match truth_of(*condition) {
                Some(true) => *a,
                Some(false) => *b,
                None => Value::either(*a, *b).unless(condition.defined != Defined::Everywhere),
            },
            _ => Value::ANY,
        }
    }

    /// The angle of the point `(x, y)`.
    fn direction(&mut self, y: Value, x: Value) -> Value {
        let both = x.defined.and(y.defined);
        let e = Reading::Exact;
        let range = if x.range.lo > 0.0 {
            y.range.div(&x.range, e).map(f::atan)
        } else if y.range.lo > 0.0 {
            let q = x.range.div(&y.range, e);
            q.map(|q| f::half_pi().sub(&f::atan(q), e))
        } else if y.range.hi < 0.0 {
            let q = x.range.div(&y.range, e);
            q.map(|q| f::half_pi().neg().sub(&f::atan(q), e))
        } else {
            None
        };
        let turn = Interval::new(-f::pi().hi, f::pi().hi);
        let trouble = x.has_infinity() || y.has_infinity();
        Value::with(self.library(range.unwrap_or(turn)), both).unless(trouble)
    }
}

/// What a comparison says on the whole box: always true, always false, or either.
#[must_use]
pub fn compare(op: Binop, a: Value, b: Value) -> Value {
    let (x, y) = (a.range, b.range);
    let both = a.defined.and(b.defined);
    if both == Defined::Nowhere {
        // Every comparison with a NaN is false, except "different".
        return match op {
            Binop::And | Binop::Or => Value::ANY,
            Binop::Ne => Value::truth(true, false),
            _ => Value::truth(false, true),
        };
    }
    let (yes, no) = match op {
        Binop::Lt => (x.hi < y.lo, x.lo >= y.hi),
        Binop::Le => (x.hi <= y.lo, x.lo > y.hi),
        Binop::Gt => (x.lo > y.hi, x.hi <= y.lo),
        Binop::Ge => (x.lo >= y.hi, x.hi < y.lo),
        Binop::Eq | Binop::Ne => {
            let same = x.is_point() && x == y;
            let apart = x.hi < y.lo || y.hi < x.lo;
            if op == Binop::Eq {
                (same, apart)
            } else {
                (apart, same && both == Defined::Everywhere)
            }
        }
        Binop::And | Binop::Or => {
            let (s, t) = (truth_of(a), truth_of(b));
            let decisive = Some(op == Binop::Or);
            if s == decisive || t == decisive {
                (op == Binop::Or, op == Binop::And)
            } else if s.is_some() && t.is_some() {
                (op == Binop::And, op == Binop::Or)
            } else {
                (false, false)
            }
        }
        _ => return Value::ANY,
    };
    let certain = both == Defined::Everywhere || op == Binop::Ne;
    Value::truth(yes && certain, no)
}

/// The truth value of a number, when it is the same for all inputs.
pub fn truth_of(a: Value) -> Option<bool> {
    if a.defined != Defined::Everywhere {
        return None;
    }
    if a.range == Interval::ZERO {
        Some(false)
    } else if a.range.contains(0.0) {
        None
    } else {
        Some(true)
    }
}

/// Whether the value is a finite number: always, never, or neither of the two is known.
#[must_use]
pub fn is_finite(a: Value, reading: Reading) -> Option<bool> {
    match a.defined {
        Defined::Nowhere => Some(false),
        // Every real number is finite, however large.
        Defined::Everywhere if reading == Reading::Exact || a.range.is_bounded() => Some(true),
        _ if reading == Reading::Computed
            && (a.range.lo == f64::INFINITY || a.range.hi == f64::NEG_INFINITY) =>
        {
            Some(false)
        }
        _ => None,
    }
}
