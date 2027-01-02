//! # Proofs over a region
//!
//! `aporia run` evaluates a model at some hundreds of points and says where it found evidence against
//! the results. This crate answers another question about the same model: does a declared rule hold
//! for *every* input of the domain, or is it broken for every input of some part of it?
//!
//! The method is old and simple. [`Interval`] arithmetic encloses what an expression can be on a box of
//! inputs (Moore, 1966); [`elementary`] does so for the elementary functions without trusting the
//! machine's; the mean value theorem tightens the result; and [`prove`] halves the boxes that cannot be
//! judged yet. What comes out is a proof in the sense of computer-assisted analysis: it depends on this
//! code and on IEEE 754 being implemented as written, and on nothing that was sampled. It has not been
//! checked by a proof assistant, and nothing here says that it has.
//!
//! A program can be read as mathematics or as what the machine calculates, and a rule can hold in one
//! reading and be broken in the other. [`Reading`] says which one a proof is about.

mod algebra;
pub mod antiderivative;
pub mod elementary;
mod evaluate;
mod exact;
pub mod finite;
mod flow;
mod gradient;
mod hypothesis;
mod induction;
mod interval;
pub mod machine;
mod polynomial;
mod prove;
mod quick;
pub mod recognise;
mod rounding;
mod series;
mod solutions;
mod squares;
mod statement;
mod system;
mod value;
mod why;

pub use algebra::Help;
pub use evaluate::{EXTERNAL, FLOW, PASSES, SINGLE, STEPS, WHOLE};
pub use exact::Written;
pub use hypothesis::{By, Hypothesis, hypothesis};
pub use induction::Induction;
pub use interval::{Interval, LIBRARY_ULPS, Reading};
pub use prove::{
    Limits, Method, Node, Part, Proof, Side, Sides, applies, hopeless, largest_rounding_error,
    prove,
};
pub use squares::Summand;
pub use statement::{Beyond, Closest, beyond, closest, without_effect};
pub use why::{Narrower, Why, narrower, why, without_value};
