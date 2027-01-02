//! # What is said about a model
//!
//! `aporia-proof` finds out where a rule holds. This crate says it: in words ([`prove`], [`examine`]), as a
//! certificate for another program, as statements and theorems in Lean, and as JSON. It reads models with what they
//! use ([`model`]), and it has the catalogue of laws ([`domains`]).
//!
//! It asks nothing of a computer but memory, and files only where a path was given. So the command line, the editor
//! and a page in a browser say the same, because they call the same.

pub mod antiderivative;
mod certificate;
pub mod check;
pub mod domains;
pub mod editor;
pub mod examine;
pub mod explain;
pub mod fmt;
pub mod grammar;
mod lean;
pub mod model;
pub mod new;
pub mod prove;
pub mod refuse;
mod uses;
