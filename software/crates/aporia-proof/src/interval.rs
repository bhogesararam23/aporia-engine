//! Interval arithmetic with the two readings of a program.
//!
//! An [`Interval`] is a pair of binary64 numbers with everything between them. The fundamental theorem
//! of interval arithmetic (Moore, 1966) is what the crate stands on: when every operation of an
//! expression is replaced by one that encloses its results, the interval that comes out encloses the
//! value of the expression for *every* choice of the inputs, not for the ones that were tried.
//!
//! The same operations are needed twice, because a program can be read in two ways ([`Reading`]):
//! as mathematics, and as what the machine calculates. For the first the end points are rounded
//! outwards. For the second they are rounded the way IEEE 754 rounds them, and since rounding to
//! nearest never reverses an order, the result still encloses every number the machine can produce.
//!
//! Outward rounding here does not touch the processor's rounding mode. The error-free transformations
//! of Knuth (`TwoSum`) and Dekker (the product, through a fused multiply-add) say whether the rounded
//! result lies above or below the exact one, so an end point moves by one step only when it has to,
//! and `2 * 3 <= 6` stays provable.

/// How the arithmetic of a program is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// In the real numbers: no rounding, no overflow, and an operation without a real value is
    /// undefined.
    Exact,
    /// In IEEE 754 binary64, rounding to nearest, as the interpreter calculates.
    Computed,
}

/// The largest error of a library function that a [`Reading::Computed`] result allows for, in units in
/// the last place. The basic operations and the square root are exact to half a unit by the standard;
/// for `exp`, `sin` and the others the standard promises nothing, so this is an assumption, together with
/// the one that the sign is right, and every proof that uses it says so.
pub const LIBRARY_ULPS: u32 = 8;

/// All numbers from `lo` to `hi`. An end point may be infinite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub lo: f64,
    pub hi: f64,
}

/// The largest magnitude below which the product's error term could itself be rounded.
const TINY: f64 = 1e-290;

impl Interval {
    pub const WHOLE: Self = Self {
        lo: f64::NEG_INFINITY,
        hi: f64::INFINITY,
    };
    pub const ZERO: Self = Self::point(0.0);
    pub const ONE: Self = Self::point(1.0);

    #[must_use]
    pub const fn point(v: f64) -> Self {
        Self { lo: v, hi: v }
    }

    #[must_use]
    pub const fn new(lo: f64, hi: f64) -> Self {
        Self { lo, hi }
    }

    #[must_use]
    pub fn contains(&self, v: f64) -> bool {
        self.lo <= v && v <= self.hi
    }

    #[must_use]
    pub fn is_point(&self) -> bool {
        self.lo == self.hi
    }

    #[must_use]
    pub fn is_bounded(&self) -> bool {
        self.lo.is_finite() && self.hi.is_finite()
    }

    #[must_use]
    pub fn width(&self) -> f64 {
        self.hi - self.lo
    }

    /// The largest absolute value in the interval.
    #[must_use]
    pub fn magnitude(&self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }

    /// A number inside, and between the end points whenever there is one there.
    #[must_use]
    pub fn midpoint(&self) -> f64 {
        let m = self.lo / 2.0 + self.hi / 2.0;
        if m.is_nan() {
            return 0.0;
        }
        m.clamp(self.lo, self.hi)
    }

    /// The smallest interval that holds both.
    #[must_use]
    pub fn hull(&self, other: &Self) -> Self {
        Self {
            lo: self.lo.min(other.lo),
            hi: self.hi.max(other.hi),
        }
    }

    /// What both hold. Two enclosures of the same number always meet; should rounding ever make them
    /// look apart, the first is returned, which is still an enclosure.
    #[must_use]
    pub fn meet(&self, other: &Self) -> Self {
        let both = Self {
            lo: self.lo.max(other.lo),
            hi: self.hi.min(other.hi),
        };
        if both.lo <= both.hi { both } else { *self }
    }

    /// Moved outwards by `ulps` units in the last place at each end.
    #[must_use]
    pub fn widened(&self, ulps: u32) -> Self {
        let mut out = *self;
        for _ in 0..ulps {
            out.lo = out.lo.next_down();
            out.hi = out.hi.next_up();
        }
        out
    }

    #[must_use]
    pub fn neg(&self) -> Self {
        Self {
            lo: -self.hi,
            hi: -self.lo,
        }
    }

    #[must_use]
    pub fn abs(&self) -> Self {
        if self.lo >= 0.0 {
            *self
        } else if self.hi <= 0.0 {
            self.neg()
        } else {
            Self {
                lo: 0.0,
                hi: self.magnitude(),
            }
        }
    }

    #[must_use]
    pub fn add(&self, other: &Self, reading: Reading) -> Self {
        Self {
            lo: sum(self.lo, other.lo, reading, Side::Down),
            hi: sum(self.hi, other.hi, reading, Side::Up),
        }
    }

    #[must_use]
    pub fn sub(&self, other: &Self, reading: Reading) -> Self {
        self.add(&other.neg(), reading)
    }

    #[must_use]
    pub fn mul(&self, other: &Self, reading: Reading) -> Self {
        let pairs = [
            (self.lo, other.lo),
            (self.lo, other.hi),
            (self.hi, other.lo),
            (self.hi, other.hi),
        ];
        let mut out = Self {
            lo: f64::INFINITY,
            hi: f64::NEG_INFINITY,
        };
        for (a, b) in pairs {
            out.lo = out.lo.min(product(a, b, reading, Side::Down));
            out.hi = out.hi.max(product(a, b, reading, Side::Up));
        }
        out
    }

    /// The square, which knows that both factors are the same number and is never negative.
    #[must_use]
    pub fn square(&self, reading: Reading) -> Self {
        let a = self.abs();
        Self {
            lo: product(a.lo, a.lo, reading, Side::Down).max(0.0),
            hi: product(a.hi, a.hi, reading, Side::Up),
        }
    }

    /// The quotient, or `None` when the divisor may be zero.
    #[must_use]
    pub fn div(&self, other: &Self, reading: Reading) -> Option<Self> {
        if other.contains(0.0) {
            return None;
        }
        let pairs = [
            (self.lo, other.lo),
            (self.lo, other.hi),
            (self.hi, other.lo),
            (self.hi, other.hi),
        ];
        let mut out = Self {
            lo: f64::INFINITY,
            hi: f64::NEG_INFINITY,
        };
        for (a, b) in pairs {
            out.lo = out.lo.min(quotient(a, b, reading, Side::Down));
            out.hi = out.hi.max(quotient(a, b, reading, Side::Up));
        }
        Some(out)
    }

    /// The square root of the part of the interval that has one.
    #[must_use]
    pub fn sqrt(&self, reading: Reading) -> Self {
        Self {
            lo: root(self.lo.max(0.0), reading, Side::Down),
            hi: root(self.hi.max(0.0), reading, Side::Up),
        }
    }

    /// Apply a function that never decreases and makes no error, such as rounding to an integer.
    #[must_use]
    pub fn monotone(&self, f: impl Fn(f64) -> f64) -> Self {
        Self {
            lo: f(self.lo),
            hi: f(self.hi),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Down,
    Up,
}

/// Move a rounded result to the side it is needed on, given the sign of `exact - rounded`.
fn directed(rounded: f64, error: f64, side: Side) -> f64 {
    match side {
        Side::Down if error < 0.0 || error.is_nan() => rounded.next_down(),
        Side::Up if error > 0.0 || error.is_nan() => rounded.next_up(),
        _ => rounded,
    }
}

/// An exact result too large for binary64 is a real number all the same: larger than the largest
/// finite one, and not infinite.
fn overflowed(rounded: f64, side: Side) -> f64 {
    match side {
        Side::Down if rounded == f64::INFINITY => f64::MAX,
        Side::Up if rounded == f64::NEG_INFINITY => f64::MIN,
        _ => rounded,
    }
}

fn sum(a: f64, b: f64, reading: Reading, side: Side) -> f64 {
    let s = a + b;
    if s.is_nan() {
        // An infinity against its opposite. Nothing is known on this side.
        return match side {
            Side::Down => f64::NEG_INFINITY,
            Side::Up => f64::INFINITY,
        };
    }
    if reading == Reading::Computed || a.is_infinite() || b.is_infinite() {
        return s;
    }
    if s.is_infinite() {
        return overflowed(s, side);
    }
    // Knuth's TwoSum: the rounding error of an addition is itself a binary64 number.
    let bb = s - a;
    let error = (a - (s - bb)) + (b - bb);
    directed(s, error, side)
}

fn product(a: f64, b: f64, reading: Reading, side: Side) -> f64 {
    if a == 0.0 || b == 0.0 {
        // Also when the other end is infinite: an unbounded end stands for arbitrarily large
        // numbers, and zero times any of them is zero.
        return 0.0;
    }
    let p = a * b;
    if reading == Reading::Computed || a.is_infinite() || b.is_infinite() {
        return p;
    }
    if p.is_infinite() {
        return overflowed(p, side);
    }
    if p.abs() < TINY {
        // The error term may underflow, so nothing is known about its sign.
        return directed(p, f64::NAN, side);
    }
    directed(p, a.mul_add(b, -p), side)
}

/// `a / b` for a divisor that is not zero.
fn quotient(a: f64, b: f64, reading: Reading, side: Side) -> f64 {
    let q = a / b;
    if q.is_nan() {
        // Both are infinite, so every ratio of that sign is possible.
        let positive = (a > 0.0) == (b > 0.0);
        return match (side, positive) {
            (Side::Down, true) | (Side::Up, false) => 0.0,
            (Side::Up, true) => f64::INFINITY,
            (Side::Down, false) => f64::NEG_INFINITY,
        };
    }
    if reading == Reading::Computed || a.is_infinite() || b.is_infinite() || a == 0.0 {
        return q;
    }
    if q.is_infinite() {
        return overflowed(q, side);
    }
    if q.abs() < TINY || a.abs() < TINY {
        return directed(q, f64::NAN, side);
    }
    let remainder = (-q).mul_add(b, a);
    directed(q, if b > 0.0 { remainder } else { -remainder }, side)
}

fn root(x: f64, reading: Reading, side: Side) -> f64 {
    let r = x.sqrt();
    if reading == Reading::Computed || x == 0.0 || x.is_infinite() {
        return r;
    }
    if x < TINY {
        return directed(r, f64::NAN, side);
    }
    directed(r, (-r).mul_add(r, x), side)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Reading::{Computed, Exact};

    #[test]
    fn an_exact_result_is_not_widened() {
        let six = Interval::point(2.0).mul(&Interval::point(3.0), Exact);
        assert_eq!(six, Interval::point(6.0));
        assert_eq!(
            Interval::point(9.0).sqrt(Exact),
            Interval::point(3.0),
            "a perfect square"
        );
        assert_eq!(
            Interval::point(1.0).div(&Interval::point(4.0), Exact),
            Some(Interval::point(0.25))
        );
    }

    #[test]
    fn a_rounded_result_is_widened_on_the_side_the_exact_one_lies() {
        // 0.1 + 0.2 rounds up to 0.30000000000000004, so only the lower end moves.
        let s = Interval::point(0.1).add(&Interval::point(0.2), Exact);
        assert_eq!(s.hi, 0.1 + 0.2);
        assert_eq!(s.lo, (0.1_f64 + 0.2).next_down());
        let third = Interval::ONE.div(&Interval::point(3.0), Exact).unwrap();
        assert!(third.lo < third.hi && third.lo.next_up() == third.hi);
    }

    #[test]
    fn as_computed_a_point_stays_the_number_the_machine_prints() {
        let s = Interval::point(0.1).add(&Interval::point(0.2), Computed);
        assert_eq!(s, Interval::point(0.1 + 0.2));
    }

    #[test]
    fn a_product_covers_every_sign() {
        let a = Interval::new(-2.0, 3.0);
        let b = Interval::new(-5.0, 1.0);
        assert_eq!(a.mul(&b, Exact), Interval::new(-15.0, 10.0));
        assert_eq!(a.square(Exact), Interval::new(0.0, 9.0));
        assert_eq!(a.abs(), Interval::new(0.0, 3.0));
    }

    #[test]
    fn a_divisor_that_may_be_zero_has_no_quotient() {
        assert!(
            Interval::ONE
                .div(&Interval::new(-1.0, 1.0), Exact)
                .is_none()
        );
        assert!(Interval::ONE.div(&Interval::new(0.0, 1.0), Exact).is_none());
    }

    #[test]
    fn beyond_the_largest_number_the_readings_part() {
        let big = Interval::point(f64::MAX);
        let exact = big.add(&big, Exact);
        assert_eq!(exact.lo, f64::MAX, "a real number, and a large one");
        assert_eq!(exact.hi, f64::INFINITY);
        assert_eq!(big.add(&big, Computed), Interval::point(f64::INFINITY));
    }

    #[test]
    fn what_underflows_is_still_enclosed() {
        let tiny = Interval::point(f64::MIN_POSITIVE);
        let p = tiny.mul(&tiny, Exact);
        assert!(p.lo <= 0.0 && p.hi > 0.0, "{p:?} must hold 4.9e-616");
    }

    #[test]
    fn two_enclosures_meet() {
        let a = Interval::new(0.0, 2.0);
        assert_eq!(a.meet(&Interval::new(1.0, 5.0)), Interval::new(1.0, 2.0));
        assert_eq!(a.meet(&Interval::new(3.0, 5.0)), a);
    }
}
