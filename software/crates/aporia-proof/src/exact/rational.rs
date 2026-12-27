//! Fractions: every number a proof by algebra calculates with is one, so nothing is ever rounded.

use super::budget::spend;
use super::natural::Natural;
use crate::interval::Interval;
use std::cmp::Ordering;

/// A fraction in lowest terms.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rational {
    negative: bool,
    top: Natural,
    bottom: Natural,
}

/// Numbers that come from binary64 have a power of two below, and that is shortened by a shift.
fn lowest_terms(top: Natural, bottom: Natural) -> (Natural, Natural) {
    if bottom.is_one() {
        return (top, bottom);
    }
    if top.is_zero() {
        return (top, Natural::one());
    }
    let twos = bottom.trailing_zeros();
    let power_of_two = bottom.bits() == twos + 1;
    let shift = twos.min(top.trailing_zeros());
    let (top, bottom) = if shift == 0 {
        (top, bottom)
    } else {
        (top.shifted_right(shift), bottom.shifted_right(shift))
    };
    if power_of_two {
        return (top, bottom);
    }
    let common = top.common_divisor(&bottom);
    if common.is_one() {
        (top, bottom)
    } else {
        (top.divided_by(&common).0, bottom.divided_by(&common).0)
    }
}

impl Rational {
    pub fn zero() -> Self {
        Self::whole(0)
    }

    pub fn one() -> Self {
        Self::whole(1)
    }

    pub fn whole(v: i64) -> Self {
        Self::make(v < 0, Natural::from(v.unsigned_abs()), Natural::one())
    }

    /// `top / bottom`.
    #[cfg(test)]
    pub fn ratio(top: i64, bottom: i64) -> Self {
        Self::whole(top).over(&Self::whole(bottom)).unwrap()
    }

    fn make(negative: bool, top: Natural, bottom: Natural) -> Self {
        let (top, bottom) = lowest_terms(top, bottom);
        Self {
            negative: negative && !top.is_zero(),
            top,
            bottom,
        }
    }

    /// The number a binary64 value is, exactly.
    pub fn of(v: f64) -> Option<Self> {
        if !v.is_finite() {
            return None;
        }
        let bits = v.to_bits();
        let exponent = (bits >> 52 & 0x7ff) as i32;
        let fraction = bits & ((1 << 52) - 1);
        let (digits, exponent) = if exponent == 0 {
            (fraction, -1074)
        } else {
            (fraction | 1 << 52, exponent - 1075)
        };
        let digits = Natural::from(digits);
        let size = exponent.unsigned_abs() as usize;
        Some(if exponent >= 0 {
            Self::make(v < 0.0, digits.shifted_left(size), Natural::one())
        } else {
            Self::make(v < 0.0, digits, Natural::one().shifted_left(size))
        })
    }

    pub fn is_zero(&self) -> bool {
        self.top.is_zero()
    }

    pub fn is_negative(&self) -> bool {
        self.negative
    }

    pub fn is_positive(&self) -> bool {
        !self.negative && !self.is_zero()
    }

    pub fn is_whole(&self) -> bool {
        self.bottom.is_one()
    }

    pub fn as_whole(&self) -> Option<i64> {
        if !self.is_whole() {
            return None;
        }
        let size = i64::try_from(self.top.to_u64()?).ok()?;
        Some(if self.negative { -size } else { size })
    }

    /// How many 32-bit digits the number takes.
    pub fn digits(&self) -> usize {
        self.top.digits() + self.bottom.digits()
    }

    pub fn neg(&self) -> Self {
        Self {
            negative: !self.negative && !self.is_zero(),
            ..self.clone()
        }
    }

    pub fn plus(&self, other: &Self) -> Self {
        let (a, b) = (self.top.mul(&other.bottom), other.top.mul(&self.bottom));
        let bottom = self.bottom.mul(&other.bottom);
        if self.negative == other.negative {
            return Self::make(self.negative, a.add(&b), bottom);
        }
        if a >= b {
            Self::make(self.negative, a.sub(&b), bottom)
        } else {
            Self::make(other.negative, b.sub(&a), bottom)
        }
    }

    pub fn minus(&self, other: &Self) -> Self {
        self.plus(&other.neg())
    }

    pub fn times(&self, other: &Self) -> Self {
        Self::make(
            self.negative != other.negative,
            self.top.mul(&other.top),
            self.bottom.mul(&other.bottom),
        )
    }

    pub fn over(&self, other: &Self) -> Option<Self> {
        (!other.is_zero()).then(|| {
            Self::make(
                self.negative != other.negative,
                self.top.mul(&other.bottom),
                self.bottom.mul(&other.top),
            )
        })
    }

    pub fn power(&self, exponent: u32) -> Self {
        Self {
            negative: self.negative && exponent % 2 == 1,
            top: self.top.power(exponent),
            bottom: self.bottom.power(exponent),
        }
    }

    /// `self^exponent mod modulus` for whole numbers, or `None` where that does not exist or would take
    /// more work than is allowed.
    pub fn power_modulo(&self, exponent: &Self, modulus: &Self) -> Option<Self> {
        let whole = self.is_whole() && exponent.is_whole() && modulus.is_whole();
        if !whole || exponent.negative || !modulus.is_positive() {
            return None;
        }
        // Each squaring is a product and a long division.
        let digits = modulus.top.digits();
        spend(4 * digits * digits * exponent.top.bits())?;
        let base = self.remainder(modulus)?.top;
        let rest = base.power_modulo(&exponent.top, &modulus.top);
        Some(Self::make(false, rest, Natural::one()))
    }

    /// The largest whole number that is not above this one.
    pub fn floor(&self) -> Self {
        let (quotient, rest) = self.top.divided_by(&self.bottom);
        let down = self.negative && !rest.is_zero();
        let size = if down {
            quotient.add(&Natural::one())
        } else {
            quotient
        };
        Self::make(self.negative, size, Natural::one())
    }

    /// The remainder that is never negative, for a divisor of either sign, as the language has it.
    pub fn remainder(&self, divisor: &Self) -> Option<Self> {
        let size = divisor.size();
        let times = self.over(&size)?.floor();
        Some(self.minus(&times.times(&size)))
    }

    pub fn size(&self) -> Self {
        Self {
            negative: false,
            ..self.clone()
        }
    }

    /// The closest pair of binary64 numbers around this one, or the number itself twice.
    pub fn enclosed(&self) -> Interval {
        if self.is_zero() {
            return Interval::ZERO;
        }
        // Enough binary digits of the quotient that the first 53 are certain.
        let shift: isize = 66 + self.bottom.bits().cast_signed() - self.top.bits().cast_signed();
        let up = shift.unsigned_abs();
        let (quotient, rest) = if shift >= 0 {
            self.top.shifted_left(up).divided_by(&self.bottom)
        } else {
            self.top.divided_by(&self.bottom.shifted_left(up))
        };
        let extra = quotient.bits() - 53;
        let digits = quotient.shifted_right(extra);
        let exact = rest.is_zero() && digits.shifted_left(extra) == quotient;
        let exponent = extra.cast_signed() - shift;
        let digits = digits.to_u64().unwrap_or(0) as f64;
        let size = if exponent > 1023 - 52 {
            Interval::new(f64::MAX, f64::INFINITY)
        } else if exponent < -1074 {
            Interval::new(0.0, f64::MIN_POSITIVE)
        } else {
            // A power of two, below 2^-1022 in the form without a leading one.
            let unit = f64::from_bits(if exponent < -1022 {
                1 << (exponent + 1074)
            } else {
                ((exponent + 1023) as u64) << 52
            });
            let low = digits * unit;
            Interval::new(low, if exact { low } else { low.next_up() })
        };
        if self.negative { size.neg() } else { size }
    }

    /// The nearest binary64 number, near enough for a guess.
    pub fn approximate(&self) -> f64 {
        self.enclosed().midpoint()
    }
}

/// The simplest fraction in an interval that is not empty: the one with the smallest denominator
/// (from the continued fractions of both ends).
pub fn simplest_between(lo: &Rational, hi: &Rational) -> Rational {
    if lo.is_negative() && !hi.is_negative() || lo.is_zero() {
        return Rational::zero();
    }
    if hi.is_negative() || hi.is_zero() {
        return simplest_between(&hi.neg(), &lo.neg()).neg();
    }
    let floor = lo.floor();
    if floor == *lo {
        return floor;
    }
    let next = floor.plus(&Rational::one());
    if next <= *hi {
        return next;
    }
    let one = Rational::one();
    match (one.over(&hi.minus(&floor)), one.over(&lo.minus(&floor))) {
        (Some(low), Some(high)) => {
            let inner = simplest_between(&low, &high);
            floor.plus(&one.over(&inner).unwrap_or_else(Rational::zero))
        }
        _ => next,
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Self) -> Ordering {
        let gap = self.minus(other);
        if gap.is_zero() {
            Ordering::Equal
        } else if gap.is_negative() {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for Rational {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        write!(f, "{}", self.top)?;
        if self.is_whole() {
            Ok(())
        } else {
            write!(f, "/{}", self.bottom)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(a: i64, b: i64) -> Rational {
        Rational::ratio(a, b)
    }

    #[test]
    fn a_binary64_number_comes_back() {
        for v in [
            0.1,
            -2.5,
            1e300,
            f64::MAX,
            3.0e-200,
            f64::MIN_POSITIVE,
            0.0,
            1.0,
            9_007_199_254_740_993.0,
        ] {
            let exact = Rational::of(v).unwrap();
            assert_eq!(exact.enclosed(), Interval::point(v), "{v}");
        }
        assert!(Rational::of(f64::NAN).is_none());
        // What is too small is enclosed and not called zero.
        let tiny = Rational::of(5e-324).unwrap().enclosed();
        assert!(tiny.lo <= 5e-324 && tiny.hi >= 5e-324);
    }

    #[test]
    fn a_third_lies_between_two_neighbours() {
        let third = r(1, 3).enclosed();
        assert_eq!(third.lo.next_up(), third.hi);
        assert!(Rational::of(third.lo).unwrap() < r(1, 3));
        assert!(Rational::of(third.hi).unwrap() > r(1, 3));
        let minus = r(-1, 3).enclosed();
        assert_eq!((minus.lo, minus.hi), (-third.hi, -third.lo));
    }

    #[test]
    fn arithmetic() {
        assert_eq!(r(1, 3).plus(&r(1, 6)), r(1, 2));
        assert_eq!(r(1, 3).minus(&r(1, 3)), Rational::zero());
        assert_eq!(r(-2, 3).power(3), r(-8, 27));
        assert_eq!(r(-7, 2).floor(), Rational::whole(-4));
        assert_eq!(
            Rational::whole(-7).remainder(&Rational::whole(3)).unwrap(),
            Rational::whole(2)
        );
        assert_eq!(r(6, -4).to_string(), "-3/2");
        assert!(r(-1, 2) < r(1, 3) && r(1, 3) < r(1, 2));
    }

    #[test]
    fn the_simplest_fraction() {
        assert_eq!(simplest_between(&r(33, 100), &r(34, 100)), r(1, 3));
        assert_eq!(simplest_between(&r(-34, 100), &r(-33, 100)), r(-1, 3));
        assert_eq!(
            simplest_between(&r(314_159, 100_000), &r(314_160, 100_000)),
            r(355, 113)
        );
        assert_eq!(simplest_between(&r(-1, 9), &r(5, 1)), Rational::zero());
    }
}
