//! # aporia-runtime
//!
//! Execution of A-IR models. Everything upstream of a Trust Atlas begins as an observation produced
//! here, so the two things this crate cares about are: one definition of each operation, shared by
//! every path, and a record of what went wrong while evaluating.
//!
//! - [`value`] — runtime values, the flags an execution raises, and the floating-point modes
//! - [`ops`] — the arithmetic itself, called by every backend
//! - [`interp`] — the scalar interpreter, which is the reference for what a model means
//! - [`exec`] — the execution boundary a campaign is actually given, with the interpreter as one
//!   implementation of it
//! - [`c`] — a model written out as C that gives the same bits as the interpreter
//!
//! The Differential channel compares the scalar runtime against `aporia_numerics::reference`, the
//! independent double-double evaluator, because that comparison exists at the point where it costs an
//! evaluation. (A lane-major batch evaluator once lived here for a vector or GPU backend. It had no
//! caller, zero-seeded the nodes it never computed and padded lanes with a literal NaN, so it was
//! removed rather than kept as a path nothing exercised; #88.)
pub mod c;
mod cube;
pub mod exec;
pub mod interp;
pub mod observe;
pub mod ops;
pub mod value;

pub use exec::{Executor, Interp, needs_adapter};
pub use interp::{Outcome, meets, run};
pub use observe::{Observation, Records};
pub use value::{ExecConfig, Flags, FpMode, Value};
