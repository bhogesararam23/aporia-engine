//! Whole numbers of any size, from zero on.
//!
//! Schoolbook arithmetic on 32-bit digits. The numbers that occur here have tens or hundreds of
//! decimal digits, where that is faster than anything clever, and it is short enough to be read.

use std::cmp::Ordering;

/// Digits in base 2^32, the lowest first, without zeros at the high end. Zero has no digits.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Natural(Vec<u32>);

const BITS: usize = 32;

impl Natural {
    /// A number of exactly these digits, for the proofs, which fix how many there are. The highest is not zero.
    #[cfg(kani)]
    pub(super) fn of_digits<const N: usize>(digits: [u32; N]) -> Self {
        Self(digits.to_vec())
    }

    pub fn zero() -> Self {
        Self(Vec::new())
    }

    pub fn one() -> Self {
        Self(vec![1])
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn is_one(&self) -> bool {
        self.0 == [1]
    }

    fn trimmed(mut digits: Vec<u32>) -> Self {
        while digits.last() == Some(&0) {
            digits.pop();
        }
        Self(digits)
    }

    /// The number of 32-bit digits.
    pub fn digits(&self) -> usize {
        self.0.len()
    }

    /// The number of binary digits.
    pub fn bits(&self) -> usize {
        self.0
            .last()
            .map_or(0, |top| self.0.len() * BITS - top.leading_zeros() as usize)
    }

    /// How many zeros the binary form ends with.
    pub fn trailing_zeros(&self) -> usize {
        match self.0.iter().position(|d| *d != 0) {
            Some(at) => at * BITS + self.0[at].trailing_zeros() as usize,
            None => 0,
        }
    }

    pub fn to_u64(&self) -> Option<u64> {
        match self.0[..] {
            [] => Some(0),
            [low] => Some(u64::from(low)),
            [low, high] => Some(u64::from(high) << BITS | u64::from(low)),
            _ => None,
        }
    }

    pub fn add(&self, other: &Self) -> Self {
        let (long, short) = if self.0.len() >= other.0.len() {
            (&self.0, &other.0)
        } else {
            (&other.0, &self.0)
        };
        let mut out = Vec::with_capacity(long.len() + 1);
        let mut carry = 0u64;
        for (i, digit) in long.iter().enumerate() {
            let sum = u64::from(*digit) + u64::from(short.get(i).copied().unwrap_or(0)) + carry;
            out.push(sum as u32);
            carry = sum >> BITS;
        }
        out.push(carry as u32);
        Self::trimmed(out)
    }

    /// `self - other`, for an `other` that is not larger.
    pub fn sub(&self, other: &Self) -> Self {
        debug_assert!(*self >= *other, "a natural number is never negative");
        let mut out = Vec::with_capacity(self.0.len());
        let mut borrow = 0i64;
        for (i, digit) in self.0.iter().enumerate() {
            let mut left =
                i64::from(*digit) - i64::from(other.0.get(i).copied().unwrap_or(0)) - borrow;
            borrow = i64::from(left < 0);
            left += borrow << BITS;
            out.push(left as u32);
        }
        Self::trimmed(out)
    }

    pub fn mul(&self, other: &Self) -> Self {
        let mut out = vec![0u32; self.0.len() + other.0.len()];
        for (i, a) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, b) in other.0.iter().enumerate() {
                let sum = u64::from(*a) * u64::from(*b) + u64::from(out[i + j]) + carry;
                out[i + j] = sum as u32;
                carry = sum >> BITS;
            }
            out[i + other.0.len()] = carry as u32;
        }
        Self::trimmed(out)
    }

    pub fn shifted_left(&self, by: usize) -> Self {
        if self.is_zero() {
            return Self::zero();
        }
        let (whole, part) = (by / BITS, by % BITS);
        let mut out = vec![0u32; whole];
        let mut carry = 0u64;
        for digit in &self.0 {
            let moved = u64::from(*digit) << part | carry;
            out.push(moved as u32);
            carry = moved >> BITS;
        }
        out.push(carry as u32);
        Self::trimmed(out)
    }

    /// Division by `2^by`, rounded down.
    pub fn shifted_right(&self, by: usize) -> Self {
        let (whole, part) = (by / BITS, by % BITS);
        let digits = self.0.get(whole..).unwrap_or(&[]);
        let out = (0..digits.len()).map(|i| {
            let high = u64::from(digits.get(i + 1).copied().unwrap_or(0));
            ((high << BITS | u64::from(digits[i])) >> part) as u32
        });
        Self::trimmed(out.collect())
    }

    /// Quotient and remainder. Long division, a digit at a time (Knuth, volume 2, algorithm D).
    ///
    /// # Panics
    /// When the divisor is zero, which every caller has to have ruled out.
    pub fn divided_by(&self, divisor: &Self) -> (Self, Self) {
        assert!(!divisor.is_zero(), "division by zero");
        if self < divisor {
            return (Self::zero(), self.clone());
        }
        if let [only] = divisor.0[..] {
            let mut rest = 0u64;
            let mut out = vec![0u32; self.0.len()];
            for i in (0..self.0.len()).rev() {
                let part = rest << BITS | u64::from(self.0[i]);
                out[i] = (part / u64::from(only)) as u32;
                rest = part % u64::from(only);
            }
            return (Self::trimmed(out), Self::from(rest));
        }
        // With the divisor's highest bit set, a digit guessed from two is at most two too large.
        let shift = divisor.0.last().map_or(0, |d| d.leading_zeros() as usize);
        let v = divisor.shifted_left(shift).0;
        let mut u = self.shifted_left(shift).0;
        u.resize(self.0.len() + 1, 0);
        let n = v.len();
        let mut out = vec![0u32; u.len() - n];
        for j in (0..out.len()).rev() {
            let top = u64::from(u[j + n]) << BITS | u64::from(u[j + n - 1]);
            let mut guess = top / u64::from(v[n - 1]);
            let mut rest = top % u64::from(v[n - 1]);
            while guess >> BITS != 0
                || guess * u64::from(v[n - 2]) > (rest << BITS | u64::from(u[j + n - 2]))
            {
                guess -= 1;
                rest += u64::from(v[n - 1]);
                if rest >> BITS != 0 {
                    break;
                }
            }
            let mut borrow = 0i64;
            let mut carry = 0u64;
            for i in 0..n {
                let part = guess * u64::from(v[i]) + carry;
                carry = part >> BITS;
                let left = i64::from(u[i + j]) - borrow - i64::from(part as u32);
                u[i + j] = left as u32;
                borrow = i64::from(left < 0);
            }
            let left = i64::from(u[j + n]) - borrow - carry.cast_signed();
            u[j + n] = left as u32;
            if left < 0 {
                guess -= 1;
                let mut carry = 0u64;
                for i in 0..n {
                    let sum = u64::from(u[i + j]) + u64::from(v[i]) + carry;
                    u[i + j] = sum as u32;
                    carry = sum >> BITS;
                }
                u[j + n] = u[j + n].wrapping_add(carry as u32);
            }
            out[j] = guess as u32;
        }
        (Self::trimmed(out), Self::trimmed(u).shifted_right(shift))
    }

    pub(super) fn to_u128(&self) -> Option<u128> {
        (self.0.len() <= 4).then(|| {
            let high_first = self.0.iter().rev();
            high_first.fold(0, |total, d| total << BITS | u128::from(*d))
        })
    }

    /// The greatest common divisor, by Euclid's algorithm.
    pub fn common_divisor(&self, other: &Self) -> Self {
        let (mut a, mut b) = (self.clone(), other.clone());
        while !b.is_zero() {
            if let (Some(mut x), Some(mut y)) = (a.to_u128(), b.to_u128()) {
                while y != 0 {
                    (x, y) = (y, x % y);
                }
                let digits = (0..4).map(|i| (x >> (i * BITS)) as u32);
                return Self::trimmed(digits.collect());
            }
            let rest = a.divided_by(&b).1;
            a = b;
            b = rest;
        }
        a
    }

    pub fn power(&self, mut exponent: u32) -> Self {
        let mut out = Self::one();
        let mut square = self.clone();
        while exponent > 0 {
            if exponent % 2 == 1 {
                out = out.mul(&square);
            }
            exponent /= 2;
            if exponent > 0 {
                square = square.mul(&square);
            }
        }
        out
    }

    /// `self^exponent mod modulus`, by repeated squaring, so that a 40-digit exponent takes about 130
    /// squarings and no number ever has more digits than the square of the modulus.
    pub fn power_modulo(&self, exponent: &Self, modulus: &Self) -> Self {
        let mut out = Self::one().divided_by(modulus).1;
        let mut square = self.divided_by(modulus).1;
        for bit in 0..exponent.bits() {
            if exponent.0[bit / BITS] >> (bit % BITS) & 1 == 1 {
                out = out.mul(&square).divided_by(modulus).1;
            }
            square = square.mul(&square).divided_by(modulus).1;
        }
        out
    }

    /// Read a number written in decimal digits.
    #[cfg(test)]
    fn parse(text: &str) -> Option<Self> {
        if text.is_empty() {
            return None;
        }
        let ten = Self::from(10);
        text.chars().try_fold(Self::zero(), |total, c| {
            let digit = c.to_digit(10)?;
            Some(total.mul(&ten).add(&Self::from(u64::from(digit))))
        })
    }
}

impl From<u64> for Natural {
    fn from(v: u64) -> Self {
        Self::trimmed(vec![v as u32, (v >> BITS) as u32])
    }
}

impl Ord for Natural {
    fn cmp(&self, other: &Self) -> Ordering {
        let lengths = self.0.len().cmp(&other.0.len());
        lengths.then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for Natural {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for Natural {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let billion = Self::from(1_000_000_000);
        let mut parts = Vec::new();
        let mut rest = self.clone();
        while !rest.is_zero() {
            let (quotient, digits) = rest.divided_by(&billion);
            parts.push(digits.to_u64().unwrap_or(0));
            rest = quotient;
        }
        write!(f, "{}", parts.pop().unwrap_or(0))?;
        parts.iter().rev().try_for_each(|p| write!(f, "{p:09}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(text: &str) -> Natural {
        Natural::parse(text).unwrap()
    }

    #[test]
    fn a_division_multiplies_back() {
        // Numbers of every length, some with digits that make the first guess too large.
        let mut seed = 7u64;
        let mut next = |digits: usize| {
            let digits = (0..digits).map(|_| {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                match seed >> 61 {
                    0 => u32::MAX,
                    1 => 0,
                    2 => 1 << 31,
                    _ => (seed >> 29) as u32,
                }
            });
            Natural::trimmed(digits.collect())
        };
        for i in 0..4000 {
            let (a, b) = (next(i % 9), next(i % 5 + 1));
            if b.is_zero() {
                continue;
            }
            let (quotient, rest) = a.divided_by(&b);
            assert!(rest < b);
            assert_eq!(quotient.mul(&b).add(&rest), a, "{a} / {b}");
        }
    }

    #[test]
    fn known_numbers() {
        let factorial = (1..=30u64).fold(Natural::one(), |p, k| p.mul(&Natural::from(k)));
        assert_eq!(factorial.to_string(), "265252859812191058636308480000000");
        assert_eq!(n("2").power(127).sub(&Natural::one()).to_string().len(), 39);
        assert_eq!(n("1000000007000000000").to_string(), "1000000007000000000");
        assert_eq!(Natural::zero().to_string(), "0");
        assert_eq!(n("462").common_divisor(&n("1071")), n("21"));
        assert_eq!(n("12").shifted_left(70).shifted_right(71), n("6"));
        assert_eq!(n("12").shifted_left(70).trailing_zeros(), 72);
    }

    #[test]
    fn a_power_in_a_remainder_class() {
        // 2^127 - 1 is prime (Lucas, 1876), and 2^128 + 1 is not (its factor is 59649589127497217).
        let mersenne = n("2").power(127).sub(&Natural::one());
        let less = mersenne.sub(&Natural::one());
        assert!(n("3").power_modulo(&less, &mersenne).is_one());
        let fermat = n("2").power(128).add(&Natural::one());
        let less = fermat.sub(&Natural::one());
        assert!(!n("3").power_modulo(&less, &fermat).is_one());
        assert!(fermat.divided_by(&n("59649589127497217")).1.is_zero());
    }
}
