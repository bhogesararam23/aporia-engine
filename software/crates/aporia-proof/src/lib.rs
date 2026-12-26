//! # Proofs over a region
//!
//! `aporia run` evaluates a model at some hundreds of points and says where it found evidence against
//! the results. This crate answers another question about the same model: does a declared rule hold
//! for *every* input of the domain, or is it broken for every input of some part of it?
//!
//! [`Interval`] arithmetic encloses what an expression can be on a box of inputs (Moore, 1966);
//! [`elementary`] does so for the elementary functions without trusting the machine's.

pub mod elementary;
mod interval;

pub use interval::{Interval, LIBRARY_ULPS, Reading};
