//! What a value is as a polynomial in the values it was made from.
//!
//! An enclosure of `x * v - v * x` is not zero, because each product is enclosed on its own. Written as a
//! polynomial the two terms are the same monomial and cancel, whatever `x` and `v` are. The laws used
//! for that (commutative, associative, distributive) hold for the real numbers only.

use crate::interval::{Interval, Reading::Exact};

/// Past these a polynomial costs more than it helps, and the value counts as a new variable.
const MOST_TERMS: usize = 12;
const HIGHEST_DEGREE: u32 = 8;

/// The variables of a term with their exponents, in the order of the variables.
pub type Monomial = Vec<(u64, u32)>;

/// Terms in the order of their monomials, none twice and none zero.
#[derive(Clone, Debug, PartialEq)]
pub struct Polynomial {
    terms: Vec<(Monomial, Interval)>,
}

impl Polynomial {
    pub fn constant(value: Interval) -> Self {
        Self::of(vec![(Vec::new(), value)]).0
    }

    pub fn variable(which: u64) -> Self {
        Self::of(vec![(vec![(which, 1)], Interval::ONE)]).0
    }

    /// Sort, and add up what belongs together. Says whether there was anything of that kind.
    fn of(mut raw: Vec<(Monomial, Interval)>) -> (Self, bool) {
        raw.sort_by(|a, b| a.0.cmp(&b.0));
        let before = raw.len();
        let mut terms: Vec<(Monomial, Interval)> = Vec::with_capacity(before);
        for (monomial, factor) in raw {
            match terms.last_mut() {
                Some((last, total)) if *last == monomial => *total = total.add(&factor, Exact),
                _ => terms.push((monomial, factor)),
            }
        }
        let merged = terms.len() < before;
        terms.retain(|(_, factor)| *factor != Interval::ZERO);
        (Self { terms }, merged)
    }

    /// `self + other`, and whether terms met.
    pub fn plus(&self, other: &Self) -> Option<(Self, bool)> {
        let all = self.terms.iter().chain(&other.terms).cloned().collect();
        let (sum, merged) = Self::of(all);
        (sum.terms.len() <= MOST_TERMS).then_some((sum, merged))
    }

    pub fn times(&self, other: &Self) -> Option<Self> {
        let mut all = Vec::with_capacity(self.terms.len() * other.terms.len());
        for (a, x) in &self.terms {
            for (b, y) in &other.terms {
                all.push((product(a, b)?, x.mul(y, Exact)));
            }
        }
        let (out, _) = Self::of(all);
        (out.terms.len() <= MOST_TERMS).then_some(out)
    }

    pub fn terms(&self) -> &[(Monomial, Interval)] {
        &self.terms
    }
}

fn product(a: &Monomial, b: &Monomial) -> Option<Monomial> {
    let mut out: Monomial = a.clone();
    for (which, power) in b {
        match out.binary_search_by_key(which, |(w, _)| *w) {
            Ok(at) => out[at].1 += power,
            Err(at) => out.insert(at, (*which, *power)),
        }
    }
    (out.iter().map(|(_, power)| power).sum::<u32>() <= HIGHEST_DEGREE).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(v: f64) -> Polynomial {
        Polynomial::constant(Interval::point(v))
    }

    #[test]
    fn the_binomial_formula_cancels() {
        let (x, y) = (Polynomial::variable(1), Polynomial::variable(2));
        let sum = x.plus(&y).unwrap().0;
        let square = sum.times(&sum).unwrap();
        assert_eq!(square.terms().len(), 3);
        let expanded = [
            x.times(&x).unwrap(),
            y.times(&x).unwrap().times(&number(2.0)).unwrap(),
            y.times(&y).unwrap(),
        ];
        let mut rest = square;
        for part in expanded {
            let (next, met) = rest.plus(&part.times(&number(-1.0)).unwrap()).unwrap();
            assert!(met);
            rest = next;
        }
        assert!(rest.terms().is_empty(), "{rest:?}");
    }

    #[test]
    fn what_grows_too_large_is_given_up() {
        let x = Polynomial::variable(1);
        let mut power = x.clone();
        for _ in 1..HIGHEST_DEGREE {
            power = power.times(&x).unwrap();
        }
        assert!(power.times(&x).is_none());
        let mut sum = number(1.0);
        for which in 1..MOST_TERMS as u64 {
            sum = sum.plus(&Polynomial::variable(which)).unwrap().0;
        }
        assert!(sum.plus(&Polynomial::variable(99)).is_none());
    }
}
