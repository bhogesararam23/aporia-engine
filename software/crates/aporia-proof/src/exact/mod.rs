//! Exact arithmetic: whole numbers, fractions and polynomials without any rounding.
//!
//! Interval arithmetic proves an inequality with room to spare. Where both sides meet there is none,
//! and what is needed is algebra in numbers that are what they say.

mod bernstein;
mod budget;
mod form;
mod natural;
#[cfg(kani)]
mod proofs;
mod rational;

pub use bernstein::{Side, Sign, sign};
pub use budget::{spend, with_budget};
pub use form::{Form, Monomial, Variable, Written};
pub(crate) use natural::Natural;
pub use rational::{Rational, simplest_between};
