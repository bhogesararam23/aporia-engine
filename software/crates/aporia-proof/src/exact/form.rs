//! Polynomials in several variables with fractions as coefficients.

use super::budget::spend;
use super::rational::Rational;
use crate::interval::{Interval, Reading};
use std::collections::BTreeMap;

/// Past these a polynomial is given up: the proof would take longer than it is worth.
const MOST_TERMS: usize = 3000;
const HIGHEST_DEGREE: u32 = 80;

/// The number of a variable.
pub type Variable = usize;

/// The variables of a term with their exponents, in the order of the variables.
pub type Monomial = Vec<(Variable, u32)>;

/// A polynomial as plain data: each term with its factor, as a whole number or a fraction such as
/// `-3/2`, and its variables with their exponents.
pub type Written = Vec<(String, Monomial)>;

/// A polynomial: its terms, none of them zero.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Form {
    terms: BTreeMap<Monomial, Rational>,
}

fn product(a: &Monomial, b: &Monomial) -> Monomial {
    let mut out = a.clone();
    for (which, power) in b {
        match out.binary_search_by_key(which, |(w, _)| *w) {
            Ok(at) => out[at].1 += power,
            Err(at) => out.insert(at, (*which, *power)),
        }
    }
    out
}

fn degree(monomial: &Monomial) -> u32 {
    monomial.iter().map(|(_, power)| power).sum()
}

impl Form {
    pub fn zero() -> Self {
        Self::default()
    }

    pub fn one() -> Self {
        Self::number(&Rational::one())
    }

    pub fn number(value: &Rational) -> Self {
        Self::term(Vec::new(), value)
    }

    pub fn variable(which: Variable) -> Self {
        Self::term(vec![(which, 1)], &Rational::one())
    }

    pub fn term(monomial: Monomial, factor: &Rational) -> Self {
        let mut out = Self::zero();
        out.gain(monomial, factor);
        out
    }

    /// Add one term.
    pub fn gain(&mut self, monomial: Monomial, factor: &Rational) {
        let now = match self.terms.get(&monomial) {
            Some(before) => before.plus(factor),
            None => factor.clone(),
        };
        if now.is_zero() {
            self.terms.remove(&monomial);
        } else {
            self.terms.insert(monomial, now);
        }
    }

    pub fn terms(&self) -> impl Iterator<Item = (&Monomial, &Rational)> {
        self.terms.iter()
    }

    /// How much there is to work with: the digits of all coefficients, and something for each term.
    fn size(&self) -> usize {
        let digits: usize = self.terms.values().map(Rational::digits).sum();
        digits + 2 * self.terms.len()
    }

    /// The terms as text and numbers, for a reader that knows nothing of this crate.
    pub fn written(&self) -> Written {
        let term = |(m, f): (&Monomial, &Rational)| (f.to_string(), m.clone());
        self.terms.iter().map(term).collect()
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    /// The number, when it is one.
    pub fn as_number(&self) -> Option<Rational> {
        match self.terms.len() {
            0 => Some(Rational::zero()),
            1 => self.terms.get(&Vec::new()).cloned(),
            _ => None,
        }
    }

    pub fn degree(&self) -> u32 {
        self.terms.keys().map(degree).max().unwrap_or(0)
    }

    pub fn degree_in(&self, which: Variable) -> u32 {
        let of = |m: &Monomial| m.iter().find(|(w, _)| *w == which).map_or(0, |(_, p)| *p);
        self.terms.keys().map(of).max().unwrap_or(0)
    }

    /// The variables that occur, in order.
    pub fn variables(&self) -> Vec<Variable> {
        let mut out: Vec<Variable> = self
            .terms
            .keys()
            .flat_map(|m| m.iter().map(|(w, _)| *w))
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    pub fn plus(&self, other: &Self) -> Self {
        let mut out = self.clone();
        for (monomial, factor) in &other.terms {
            out.gain(monomial.clone(), factor);
        }
        out
    }

    pub fn minus(&self, other: &Self) -> Self {
        self.plus(&other.neg())
    }

    pub fn neg(&self) -> Self {
        self.scaled(&Rational::whole(-1))
    }

    pub fn scaled(&self, by: &Rational) -> Self {
        if by.is_zero() {
            return Self::zero();
        }
        let terms = self.terms.iter().map(|(m, f)| (m.clone(), f.times(by)));
        Self {
            terms: terms.collect(),
        }
    }

    /// The product, or `None` when it grows too large to be worth following.
    pub fn times(&self, other: &Self) -> Option<Self> {
        if self.degree() + other.degree() > HIGHEST_DEGREE {
            return None;
        }
        spend(self.size() * other.size())?;
        let mut out = Self::zero();
        for (a, x) in &self.terms {
            for (b, y) in &other.terms {
                out.gain(product(a, b), &x.times(y));
            }
            if out.terms.len() > MOST_TERMS {
                return None;
            }
        }
        Some(out)
    }

    pub fn power(&self, exponent: u32) -> Option<Self> {
        (0..exponent).try_fold(Self::one(), |out, _| out.times(self))
    }

    /// The polynomial with `which` as its only variable: the coefficient of each of its powers.
    pub fn along(&self, which: Variable) -> Vec<Self> {
        let mut out = vec![Self::zero(); self.degree_in(which) as usize + 1];
        for (monomial, factor) in &self.terms {
            let mut rest = monomial.clone();
            let power = match rest.iter().position(|(w, _)| *w == which) {
                Some(at) => rest.remove(at).1,
                None => 0,
            };
            out[power as usize].gain(rest, factor);
        }
        out
    }

    /// Put a polynomial in the place of a variable.
    pub fn with(&self, which: Variable, instead: &Self) -> Option<Self> {
        let parts = self.along(which);
        let mut out = Self::zero();
        for part in parts.iter().rev() {
            out = out.times(instead)?.plus(part);
        }
        Some(out)
    }

    pub fn derivative(&self, which: Variable) -> Self {
        let mut out = Self::zero();
        for (monomial, factor) in &self.terms {
            let Some(at) = monomial.iter().position(|(w, _)| *w == which) else {
                continue;
            };
            let mut rest = monomial.clone();
            let power = rest[at].1;
            if power == 1 {
                rest.remove(at);
            } else {
                rest[at].1 -= 1;
            }
            out.gain(rest, &factor.times(&Rational::whole(i64::from(power))));
        }
        out
    }

    /// Every value it takes while its variables stay in their ranges, not tightly.
    pub fn enclosed(&self, ranges: &[Interval]) -> Interval {
        let exact = Reading::Exact;
        self.terms
            .iter()
            .fold(Interval::ZERO, |total, (monomial, factor)| {
                let term = monomial
                    .iter()
                    .fold(factor.enclosed(), |t, (which, power)| {
                        let range = ranges.get(*which).copied().unwrap_or(Interval::WHOLE);
                        t.mul(&crate::elementary::powi(range, *power), exact)
                    });
                total.add(&term, exact)
            })
    }

    /// Its approximate value at a point.
    pub fn approximate(&self, at: &[f64]) -> f64 {
        let value = |(monomial, factor): (&Monomial, &Rational)| {
            let powers = monomial.iter().map(|(w, p)| at[*w].powi(p.cast_signed()));
            factor.approximate() * powers.product::<f64>()
        };
        self.terms.iter().map(value).sum()
    }

    /// `self / other`, when nothing is left over.
    pub fn divided_by(&self, other: &Self) -> Option<Self> {
        if let Some(number) = other.as_number() {
            return Some(self.scaled(&Rational::one().over(&number)?));
        }
        let which = *other.variables().last()?;
        let divisor = other.along(which);
        let lead = divisor.last()?;
        let mut rest = self.clone();
        let mut out = Self::zero();
        while !rest.is_zero() {
            spend(rest.size())?;
            let parts = rest.along(which);
            let shift = parts.len().checked_sub(divisor.len())?;
            let factor = parts.last()?.divided_by(lead)?;
            let shift = Self::term(
                if shift == 0 {
                    Vec::new()
                } else {
                    vec![(which, shift as u32)]
                },
                &Rational::one(),
            );
            let part = factor.times(&shift)?;
            rest = rest.minus(&part.times(other)?);
            out = out.plus(&part);
        }
        Some(out)
    }

    /// Divided by a number, so that the first coefficient is one: common divisors are only determined
    /// up to such a factor.
    fn monic(&self) -> Self {
        let first = self.terms.values().next_back();
        match first.and_then(|f| Rational::one().over(f)) {
            Some(inverse) => self.scaled(&inverse),
            None => self.clone(),
        }
    }

    /// The greatest common divisor, by Euclid's algorithm for the polynomials in one variable whose
    /// coefficients are polynomials in the others, each time freed of the coefficients' own divisor.
    pub fn common_divisor(&self, other: &Self) -> Option<Self> {
        if self.is_zero() {
            return Some(other.monic());
        }
        if other.is_zero() {
            return Some(self.monic());
        }
        let both = self.variables();
        let Some(which) = both.into_iter().rev().find(|w| other.degree_in(*w) > 0) else {
            // No variable in common, so only a number divides both, or a factor inside the
            // coefficients of a variable that just one of them has.
            return Some(Self::one());
        };
        let (own, theirs) = (self.content(which)?, other.content(which)?);
        let (mut a, mut b) = (self.divided_by(&own)?, other.divided_by(&theirs)?);
        if a.degree_in(which) < b.degree_in(which) {
            std::mem::swap(&mut a, &mut b);
        }
        while !b.is_zero() {
            if b.degree_in(which) == 0 {
                a = Self::one();
                break;
            }
            let rest = a.pseudo_remainder(&b, which)?;
            a = b;
            b = if rest.is_zero() {
                rest
            } else {
                rest.divided_by(&rest.content(which)?)?
            };
        }
        let common = own.common_divisor(&theirs)?;
        Some(common.times(&a)?.monic())
    }

    /// The common divisor of the coefficients of the powers of `which`.
    fn content(&self, which: Variable) -> Option<Self> {
        let mut out = Self::zero();
        for part in self.along(which) {
            if part.is_zero() {
                continue;
            }
            out = out.common_divisor(&part)?;
            if out.as_number().is_some() {
                return Some(Self::one());
            }
        }
        Some(out)
    }

    fn pseudo_remainder(&self, other: &Self, which: Variable) -> Option<Self> {
        let divisor = other.along(which);
        let lead = divisor.last()?;
        let mut rest = self.clone();
        while !rest.is_zero() && rest.degree_in(which) as usize + 1 >= divisor.len() {
            let shift = rest.degree_in(which) as usize + 1 - divisor.len();
            let top = rest.along(which).pop()?;
            let power = Self::variable(which).power(shift as u32)?;
            let part = other.times(&top)?.times(&power)?;
            rest = rest.times(lead)?.minus(&part);
        }
        Some(rest)
    }

    /// Write the polynomial as `square^2 * rest`, with as much in the square as there is.
    ///
    /// A polynomial that is never negative and touches zero inside a region does so with an even
    /// power. Without that factor it no longer touches, and what is left has room to spare. The
    /// repeated factors are those it has in common with its own derivative.
    pub fn without_squares(&self) -> Option<(Self, Self)> {
        let (mut square, mut rest) = (Self::one(), self.clone());
        for which in self.variables() {
            loop {
                let slope = rest.derivative(which);
                if slope.is_zero() {
                    break;
                }
                let repeated = rest.common_divisor(&slope)?;
                if repeated.degree_in(which) == 0 {
                    break;
                }
                let once = rest.divided_by(&repeated)?;
                let twice = repeated.common_divisor(&once)?;
                rest = rest.divided_by(&twice)?.divided_by(&twice)?;
                square = square.times(&twice)?;
            }
        }
        Some((square, rest))
    }
}

#[cfg(test)]
mod tests {
    use super::super::budget::with_budget;
    use super::*;

    fn x() -> Form {
        Form::variable(0)
    }

    fn y() -> Form {
        Form::variable(1)
    }

    fn n(v: i64) -> Form {
        Form::number(&Rational::whole(v))
    }

    fn mul(parts: &[&Form]) -> Form {
        parts
            .iter()
            .fold(Form::one(), |out, part| out.times(part).unwrap())
    }

    #[test]
    fn a_product_divides_back() {
        with_budget(1_000_000, || {
            let a = mul(&[&x(), &x()]).minus(&mul(&[&n(3), &y()])).plus(&n(1));
            let b = mul(&[&x(), &y()]).plus(&n(2));
            let both = mul(&[&a, &b]);
            assert_eq!(both.divided_by(&a), Some(b.clone()));
            assert_eq!(both.divided_by(&b), Some(a.clone()));
            assert_eq!(both.plus(&n(1)).divided_by(&a), None, "something is left");
        });
    }

    #[test]
    fn the_common_divisor() {
        with_budget(1_000_000, || {
            let gap = x().minus(&y());
            let a = mul(&[&gap, &gap, &x().plus(&n(1))]);
            let b = mul(&[&gap, &y().plus(&n(5)), &n(7)]);
            let common = a.common_divisor(&b).unwrap();
            assert!(common == gap || common == gap.neg(), "{common:?}");
            assert_eq!(x().common_divisor(&y()).unwrap(), Form::one());
            // A divisor that sits in the coefficients.
            let (a, b) = (mul(&[&y(), &x()]).plus(&y()), mul(&[&y(), &x(), &x()]));
            assert_eq!(a.common_divisor(&b).unwrap(), y());
        });
    }

    #[test]
    fn squares_are_taken_out() {
        with_budget(1_000_000, || {
            // Young's inequality with a = x and b = y^2: x^3 - 3 x y^2 + 2 y^3 = (x - y)^2 (x + 2y).
            let f = mul(&[&x(), &x(), &x()])
                .minus(&mul(&[&n(3), &x(), &y(), &y()]))
                .plus(&mul(&[&n(2), &y(), &y(), &y()]));
            let (square, rest) = f.without_squares().unwrap();
            assert_eq!(mul(&[&square, &square, &rest]), f);
            assert_eq!((square.degree(), rest.degree()), (1, 1));
            // To the fifth power, in one variable.
            let f = x().minus(&n(1)).power(5).unwrap();
            let (square, rest) = f.without_squares().unwrap();
            assert_eq!((square.degree(), rest.degree()), (2, 1));
            assert_eq!(mul(&[&square, &square, &rest]), f);
        });
    }

    #[test]
    fn a_polynomial_in_the_place_of_a_variable() {
        with_budget(1_000_000, || {
            let f = mul(&[&x(), &x()]).plus(&y());
            let g = f.with(0, &y().plus(&n(1))).unwrap();
            // (y + 1)^2 + y = y^2 + 3y + 1
            assert_eq!(g, mul(&[&y(), &y()]).plus(&mul(&[&n(3), &y()])).plus(&n(1)));
            assert_eq!(f.derivative(0), mul(&[&n(2), &x()]));
        });
    }
}
