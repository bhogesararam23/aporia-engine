//! The sign of a polynomial on a box, from its Bernstein coefficients.
//!
//! On the unit box a polynomial is an average of its Bernstein coefficients, with weights that are
//! never negative (Bernstein, 1912; Cargo and Shisha, 1966). So it lies between the smallest and the
//! largest one, and it reaches the ones at the corners. Everything is calculated in fractions, so "not
//! negative" is not "not negative up to rounding", and a polynomial that is zero in a corner is judged
//! correctly.

use super::budget::spend;
use super::form::{Form, Variable};
use super::rational::Rational;

/// Larger tables than this are not made.
const MOST_COEFFICIENTS: usize = 4000;

/// The Bernstein coefficients of a polynomial on a box, as a table with one axis per variable.
///
/// At first each still has the binomial coefficients in it as factors. They are positive, so the signs
/// are the same, and without dividing by them the fractions stay powers of two.
struct Table {
    /// The degree in each variable, plus one.
    lengths: Vec<usize>,
    /// The last variable changes fastest.
    values: Vec<Rational>,
    /// The binomial factors are still in.
    scaled: bool,
}

/// What is known about the sign on the whole box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Positive,
    NotNegative,
    NotPositive,
    Negative,
}

/// A side of the box.
pub type Side = (Rational, Rational);

/// Judge the sign of `form`, whose variable `v` stays in `sides[v]`, looking at no more than `most`
/// parts of the box.
pub fn sign(form: &Form, sides: &[Side], most: usize) -> Option<Sign> {
    if let Some(number) = form.as_number() {
        return Some(match (number.is_positive(), number.is_negative()) {
            (true, _) => Sign::Positive,
            (_, true) => Sign::Negative,
            _ => Sign::NotNegative,
        });
    }
    let mut waiting = vec![Table::of(form, sides)?];
    let mut looked = 0;
    let mut found: Option<Sign> = None;
    while let Some(mut table) = waiting.pop() {
        looked += 1;
        let Some(here) = table.sign() else {
            if looked >= most || table.mixed_corners() {
                return None;
            }
            table.pay(2)?;
            table.divide_by_binomials();
            let (a, b) = table.halves();
            waiting.extend([b, a]);
            continue;
        };
        found = Some(match (found, here) {
            (None, s) => s,
            (Some(f), s) if f == s => s,
            (Some(Sign::Positive | Sign::NotNegative), Sign::Positive | Sign::NotNegative) => {
                Sign::NotNegative
            }
            (Some(Sign::Negative | Sign::NotPositive), Sign::Negative | Sign::NotPositive) => {
                Sign::NotPositive
            }
            _ => return None,
        });
    }
    found
}

impl Table {
    fn of(form: &Form, sides: &[Side]) -> Option<Self> {
        let variables: Vec<Variable> = form.variables();
        let lengths: Vec<usize> = variables
            .iter()
            .map(|v| form.degree_in(*v) as usize + 1)
            .collect();
        let size = lengths
            .iter()
            .try_fold(1usize, |n, l| n.checked_mul(*l))
            .filter(|n| *n <= MOST_COEFFICIENTS)?;
        let mut table = Self {
            values: vec![Rational::zero(); size],
            lengths,
            scaled: true,
        };
        for (monomial, factor) in form.terms() {
            let mut at = 0;
            for (axis, v) in variables.iter().enumerate() {
                let power = monomial.iter().find(|(w, _)| w == v).map_or(0, |(_, p)| *p);
                at = at * table.lengths[axis] + power as usize;
            }
            table.values[at] = factor.clone();
        }
        table.pay(4 * variables.len())?;
        for (axis, v) in variables.iter().enumerate() {
            let (lo, hi) = sides.get(*v)?;
            table.along(axis, |line| to_bernstein(line, lo, &hi.minus(lo)));
        }
        Some(table)
    }

    /// Pay for going through the table along its longest side this many times.
    fn pay(&self, times: usize) -> Option<()> {
        let longest = self.lengths.iter().max().copied().unwrap_or(1);
        let digits: usize = self.values.iter().map(Rational::digits).sum();
        // Every sum of two fractions is brought to lowest terms, which goes with the square.
        let each = digits / self.values.len().max(1) + 1;
        spend(times * longest * self.values.len() * each * each)
    }

    /// Apply `f` to every line of the table that runs along `axis`.
    fn along(&mut self, axis: usize, f: impl Fn(&mut [Rational])) {
        let step: usize = self.lengths[axis + 1..].iter().product();
        let length = self.lengths[axis];
        for start in 0..self.values.len() {
            if !(start / step).is_multiple_of(length) {
                continue;
            }
            let mut line: Vec<Rational> = (0..length)
                .map(|i| self.values[start + i * step].clone())
                .collect();
            f(&mut line);
            for (i, value) in line.into_iter().enumerate() {
                self.values[start + i * step] = value;
            }
        }
    }

    fn divide_by_binomials(&mut self) {
        if !std::mem::take(&mut self.scaled) {
            return;
        }
        for axis in 0..self.lengths.len() {
            self.along(axis, |line| {
                let mut binomial = Rational::one();
                let mut left = line.len() as u32 - 1;
                for (k, value) in (1..).zip(line.iter_mut()) {
                    if let Some(divided) = value.over(&binomial) {
                        *value = divided;
                    }
                    let next = binomial
                        .times(&Rational::whole(left.into()))
                        .over(&Rational::whole(k));
                    left = left.saturating_sub(1);
                    binomial = next.unwrap_or_else(Rational::one);
                }
            });
        }
    }

    fn sign(&self) -> Option<Sign> {
        let any = |test: fn(&Rational) -> bool| self.values.iter().any(test);
        match (
            any(Rational::is_negative),
            any(Rational::is_positive),
            any(Rational::is_zero),
        ) {
            (false, true, false) => Some(Sign::Positive),
            (false, _, _) => Some(Sign::NotNegative),
            (true, false, false) => Some(Sign::Negative),
            (true, false, true) => Some(Sign::NotPositive),
            _ => None,
        }
    }

    /// The polynomial takes both signs in the corners, so no division of the box helps.
    fn mixed_corners(&self) -> bool {
        let (mut above, mut below) = (false, false);
        for corner in 0..1usize << self.lengths.len() {
            let at = self
                .lengths
                .iter()
                .enumerate()
                .fold(0, |at, (axis, l)| at * l + (corner >> axis & 1) * (l - 1));
            above |= self.values[at].is_positive();
            below |= self.values[at].is_negative();
        }
        above && below
    }

    /// Both halves of the box, by de Casteljau's algorithm, across the axis where the coefficients
    /// change most.
    fn halves(&self) -> (Self, Self) {
        let changes = (0..self.lengths.len()).map(|axis| {
            let step: usize = self.lengths[axis + 1..].iter().product();
            let mut most = 0.0_f64;
            for (at, value) in self.values.iter().enumerate() {
                if at / step % self.lengths[axis] + 1 < self.lengths[axis] {
                    let change = self.values[at + step].minus(value);
                    most = most.max(change.size().approximate());
                }
            }
            most
        });
        let axis = changes
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(0, |(axis, _)| axis);
        let half = |right: bool| {
            let mut out = Self {
                lengths: self.lengths.clone(),
                values: self.values.clone(),
                scaled: false,
            };
            out.along(axis, |line| casteljau(line, right));
            out
        };
        (half(false), half(true))
    }
}

/// From the coefficients of the powers of `x` to the Bernstein coefficients on `[lo, lo + width]`, each
/// times its binomial coefficient: `c_i = sum over j of a_j binomial(n - j, i - j)`.
fn to_bernstein(line: &mut [Rational], lo: &Rational, width: &Rational) {
    let n = line.len() - 1;
    // x = lo + width * t, by Horner's scheme.
    if !lo.is_zero() {
        for i in 0..n {
            for j in (i..n).rev() {
                line[j] = line[j].plus(&line[j + 1].times(lo));
            }
        }
    }
    let mut scale = Rational::one();
    for value in line.iter_mut() {
        *value = value.times(&scale);
        scale = scale.times(width);
    }
    // The same scheme with the coefficients in the opposite order and a shift by one.
    for i in 0..n {
        for j in 1..=n - i {
            line[j] = line[j].plus(&line[j - 1]);
        }
    }
}

fn casteljau(line: &mut [Rational], right: bool) {
    let half = Rational::of(0.5).unwrap_or_else(Rational::one);
    let n = line.len() - 1;
    for i in 0..n {
        if right {
            for j in 0..n - i {
                line[j] = line[j].plus(&line[j + 1]).times(&half);
            }
        } else {
            for j in (i + 1..=n).rev() {
                line[j] = line[j].plus(&line[j - 1]).times(&half);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::budget::with_budget;
    use super::*;

    fn sign(form: &Form, sides: &[Side], most: usize) -> Option<Sign> {
        with_budget(1_000_000, || super::sign(form, sides, most)).0
    }

    fn polynomial(factors: &[i64]) -> Form {
        let mut out = Form::zero();
        for (power, factor) in factors.iter().enumerate() {
            let monomial = if power == 0 {
                Vec::new()
            } else {
                vec![(0, power as u32)]
            };
            out.gain(monomial, &Rational::whole(*factor));
        }
        out
    }

    fn side(lo: i64, hi: i64) -> Side {
        (Rational::whole(lo), Rational::whole(hi))
    }

    #[test]
    fn the_coefficients_of_a_square() {
        // x^2 on [0, 1] has the coefficients 0, 0, 1, and x^2 on [-1, 1] has 1, -1, 1.
        let table = |lo| {
            let make = || Table::of(&polynomial(&[0, 0, 1]), &[side(lo, 1)]);
            let mut table = with_budget(1_000_000, make).0.unwrap();
            table.divide_by_binomials();
            table
        };
        assert_eq!(table(0).values, polynomial_values(&[0, 0, 1]));
        let table = table(-1);
        assert_eq!(table.values, polynomial_values(&[1, -1, 1]));
        let (left, right) = table.halves();
        assert_eq!(left.values, polynomial_values(&[1, 0, 0]));
        assert_eq!(right.values, polynomial_values(&[0, 0, 1]));
    }

    fn polynomial_values(v: &[i64]) -> Vec<Rational> {
        v.iter().map(|v| Rational::whole(*v)).collect()
    }

    #[test]
    fn signs() {
        // x^2 - x + 1 is positive everywhere, and one table does not see it.
        let f = polynomial(&[1, -1, 1]);
        assert_eq!(sign(&f, &[side(-9, 9)], 100), Some(Sign::Positive));
        // x (3 - x) touches zero at both ends.
        let f = polynomial(&[0, 3, -1]);
        assert_eq!(sign(&f, &[side(0, 3)], 1), Some(Sign::NotNegative));
        assert_eq!(sign(&f, &[side(0, 4)], 100), None, "it changes its sign");
        assert_eq!(sign(&f, &[side(4, 5)], 100), Some(Sign::Negative));
        // (3x - 1)^2 touches zero at a third, where no halving ever ends.
        let f = polynomial(&[1, -6, 9]);
        assert_eq!(sign(&f, &[side(0, 1)], 100), None);
    }
}
