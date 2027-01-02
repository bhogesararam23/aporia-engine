//! Whole numbers with a sign, over the prover's natural numbers.

use crate::exact::Natural;
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Int {
    negative: bool,
    size: Natural,
}

impl Int {
    pub(super) fn new(negative: bool, size: Natural) -> Self {
        let negative = negative && !size.is_zero();
        Self { negative, size }
    }

    pub(super) fn of(v: i64) -> Self {
        Self::new(v < 0, Natural::from(v.unsigned_abs()))
    }

    pub(super) fn natural(size: Natural) -> Self {
        Self::new(false, size)
    }

    pub(super) fn size(&self) -> &Natural {
        &self.size
    }

    pub(super) fn is_zero(&self) -> bool {
        self.size.is_zero()
    }

    pub(super) fn is_negative(&self) -> bool {
        self.negative
    }

    pub(super) fn neg(&self) -> Self {
        Self::new(!self.negative, self.size.clone())
    }

    pub(super) fn add(&self, other: &Self) -> Self {
        if self.negative == other.negative {
            return Self::new(self.negative, self.size.add(&other.size));
        }
        match self.size.cmp(&other.size) {
            Ordering::Less => Self::new(other.negative, other.size.sub(&self.size)),
            _ => Self::new(self.negative, self.size.sub(&other.size)),
        }
    }

    pub(super) fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    pub(super) fn mul(&self, other: &Self) -> Self {
        Self::new(self.negative != other.negative, self.size.mul(&other.size))
    }

    /// Division that is known to leave no remainder.
    pub(super) fn exactly(&self, divisor: &Self) -> Self {
        let (quotient, rest) = self.size.divided_by(&divisor.size);
        debug_assert!(rest.is_zero(), "the division was to be exact");
        Self::new(self.negative != divisor.negative, quotient)
    }

    /// The whole number nearest to `self / divisor`, a half going away from zero.
    pub(super) fn nearest(&self, divisor: &Self) -> Self {
        let (mut quotient, rest) = self.size.divided_by(&divisor.size);
        if rest.add(&rest) >= divisor.size {
            quotient = quotient.add(&Natural::one());
        }
        Self::new(self.negative != divisor.negative, quotient)
    }
}
