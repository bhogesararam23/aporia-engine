//! Constants to as many places as are wanted, as whole numbers: the constant times a power of ten, cut off.
//!
//! Each is a series whose terms shrink by a factor, so that it is summed until a term is nothing.

use super::integer::Int;
use crate::exact::Natural;

/// Places that are calculated beyond those that are asked for, and then cut.
const GUARD: u32 = 24;

/// A constant that a number may be written with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Constant {
    Pi,
    E,
    Log2,
    Log3,
    Log5,
    Sqrt2,
    Sqrt3,
    Sqrt5,
    Phi,
    Zeta3,
    Catalan,
    Gamma,
}

impl Constant {
    pub const ALL: [Self; 12] = [
        Self::Pi,
        Self::E,
        Self::Log2,
        Self::Log3,
        Self::Log5,
        Self::Sqrt2,
        Self::Sqrt3,
        Self::Sqrt5,
        Self::Phi,
        Self::Zeta3,
        Self::Catalan,
        Self::Gamma,
    ];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Pi => "pi",
            Self::E => "e",
            Self::Log2 => "log2",
            Self::Log3 => "log3",
            Self::Log5 => "log5",
            Self::Sqrt2 => "sqrt2",
            Self::Sqrt3 => "sqrt3",
            Self::Sqrt5 => "sqrt5",
            Self::Phi => "phi",
            Self::Zeta3 => "zeta3",
            Self::Catalan => "catalan",
            Self::Gamma => "gamma",
        }
    }

    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// The constant times `unit`, to within a few units in the last place.
    fn times(self, unit: &Natural) -> Natural {
        let n = |v: u64| Natural::from(v);
        let root = |v: u64| square_root(&n(v).mul(unit).mul(unit));
        match self {
            Self::Pi => n(16)
                .mul(&arctangent(5, unit))
                .sub(&n(4).mul(&arctangent(239, unit))),
            Self::E => exponential(unit),
            Self::Log2 => log2(unit),
            // ln 3 = ln 2 + ln 1.5, and ln 5 = 2 ln 2 + ln 1.25.
            Self::Log3 => log2(unit).add(&n(2).mul(&area_tangent(5, unit))),
            Self::Log5 => n(2).mul(&log2(unit)).add(&n(2).mul(&area_tangent(9, unit))),
            Self::Sqrt2 => root(2),
            Self::Sqrt3 => root(3),
            Self::Sqrt5 => root(5),
            Self::Phi => unit.add(&root(5)).divided_by(&n(2)).0,
            Self::Zeta3 => zeta3(unit),
            Self::Catalan => catalan(unit),
            Self::Gamma => gamma(unit),
        }
    }

    /// The constant times `10^places`, cut off.
    pub(super) fn fixed(self, places: u32) -> Natural {
        let ten = Natural::from(10);
        let more = self.times(&ten.power(places + GUARD));
        more.divided_by(&ten.power(GUARD)).0
    }
}

/// The constant in decimals, with so many places.
#[must_use]
pub fn constant_digits(constant: &Constant, places: u32) -> String {
    let digits = constant.fixed(places).to_string();
    let places = places as usize;
    let digits = format!("{digits:0>width$}", width = places + 1);
    let (whole, part) = digits.split_at(digits.len() - places);
    format!("{whole}.{part}")
}

fn square_root(n: &Natural) -> Natural {
    let mut guess = Natural::one().shifted_left(n.bits() / 2 + 1);
    loop {
        let next = guess.add(&n.divided_by(&guess).0).shifted_right(1);
        if next >= guess {
            return guess;
        }
        guess = next;
    }
}

/// The sum of `1 / ((2k+1) m^(2k+1))`, with the signs in turn if asked.
fn odd_powers(m: u64, unit: &Natural, alternating: bool) -> Natural {
    let square = Natural::from(m * m);
    let mut power = unit.divided_by(&Natural::from(m)).0;
    let (mut plus, mut minus) = (Natural::zero(), Natural::zero());
    let mut k = 0_u64;
    while !power.is_zero() {
        let term = power.divided_by(&Natural::from(2 * k + 1)).0;
        if alternating && k % 2 == 1 {
            minus = minus.add(&term);
        } else {
            plus = plus.add(&term);
        }
        power = power.divided_by(&square).0;
        k += 1;
    }
    plus.sub(&minus)
}

/// `atan(1/m)`.
fn arctangent(m: u64, unit: &Natural) -> Natural {
    odd_powers(m, unit, true)
}

/// `atanh(1/m)`.
fn area_tangent(m: u64, unit: &Natural) -> Natural {
    odd_powers(m, unit, false)
}

/// `ln 2 = 2 atanh(1/3)`.
fn log2(unit: &Natural) -> Natural {
    Natural::from(2).mul(&area_tangent(3, unit))
}

fn exponential(unit: &Natural) -> Natural {
    let (mut sum, mut term, mut k) = (Natural::zero(), unit.clone(), 1_u64);
    while !term.is_zero() {
        sum = sum.add(&term);
        term = term.divided_by(&Natural::from(k)).0;
        k += 1;
    }
    sum
}

/// `5/2` times the sum of `(-1)^(k+1) / (k^3 binom(2k, k))`.
fn zeta3(unit: &Natural) -> Natural {
    let (mut plus, mut minus) = (Natural::zero(), Natural::zero());
    // `unit / binom(2k, k)`.
    let mut over_binomial = unit.clone();
    for k in 1_u64.. {
        over_binomial = over_binomial
            .mul(&Natural::from(k))
            .divided_by(&Natural::from(2 * (2 * k - 1)))
            .0;
        let term = over_binomial.divided_by(&Natural::from(k * k * k)).0;
        if term.is_zero() {
            break;
        }
        if k % 2 == 1 {
            plus = plus.add(&term);
        } else {
            minus = minus.add(&term);
        }
    }
    let sum = plus.sub(&minus);
    sum.mul(&Natural::from(5)).divided_by(&Natural::from(2)).0
}

/// `pi/8 ln(2 + sqrt 3) + 3/8` times the sum of `1 / ((2k+1)^2 binom(2k, k))`.
fn catalan(unit: &Natural) -> Natural {
    let n = |v: u64| Natural::from(v);
    // ln(2 + sqrt 3) = 2 atanh(1 / sqrt 3) = (2 / sqrt 3) sum of (1/3)^k / (2k+1).
    let (mut series, mut power, mut k) = (Natural::zero(), unit.clone(), 0_u64);
    while !power.is_zero() {
        series = series.add(&power.divided_by(&n(2 * k + 1)).0);
        power = power.divided_by(&n(3)).0;
        k += 1;
    }
    let root = square_root(&n(3).mul(unit).mul(unit));
    let logarithm = n(2).mul(&series).mul(unit).divided_by(&root).0;

    let (mut sum, mut over_binomial) = (unit.clone(), unit.clone());
    for k in 1_u64.. {
        over_binomial = over_binomial.mul(&n(k)).divided_by(&n(2 * (2 * k - 1))).0;
        let term = over_binomial.divided_by(&n((2 * k + 1) * (2 * k + 1))).0;
        if term.is_zero() {
            break;
        }
        sum = sum.add(&term);
    }
    let first = Constant::Pi.times(unit).mul(&logarithm).divided_by(unit).0;
    first.add(&n(3).mul(&sum)).divided_by(&n(8)).0
}

/// Brent and `McMillan`'s first algorithm, with `n = 64`: its error is about `e^(-4n)`, which is `10^-111`.
fn gamma(unit: &Natural) -> Natural {
    const N: u64 = 64;
    // The terms grow to about `e^(2n)`, and a rounded term is multiplied by as much.
    let more = Natural::from(10).power(60);
    let fine = unit.mul(&more);
    let square = Int::of((N * N).cast_signed());
    // A_0 = -ln 64 = -6 ln 2, B_0 = 1.
    let mut a = Int::natural(Natural::from(6).mul(&log2(&fine))).neg();
    let mut b = Int::natural(fine);
    let (mut u, mut v) = (a.clone(), b.clone());
    for k in 1_u64.. {
        let divide = |x: &Int, by: u64| {
            let (q, _) = x.size().divided_by(&Natural::from(by));
            Int::new(x.is_negative(), q)
        };
        b = divide(&b.mul(&square), k * k);
        a = divide(&divide(&a.mul(&square), k).add(&b), k);
        u = u.add(&a);
        v = v.add(&b);
        if b.is_zero() && a.is_zero() {
            break;
        }
    }
    u.size().mul(unit).divided_by(v.size()).0
}
