//! Running the corpus: the budget sweep, the comparison, and the numbers that go into `results/`.
//!
//! The research question is about *cost*, so the primary measurement is not a single run per
//! strategy but the smallest budget at which each strategy manages the thing the entry declares:
//! detect the fault, localise it to a cell that is mostly really wrong, or — for a control — stay
//! clean. That is a doubling search over budgets, and the budgets are the declared axis of the
//! experiment rather than a wall-clock limit, so the same sweep runs on any machine.
//!
//! Every strategy runs the same driver from `aporia-search` with a different sampling rule, which is
//! what makes the comparison about placement. Nothing in this module re-implements a search.

mod archive;
mod explain;
mod plan;
mod protocol;
mod results;
mod sweep;
mod verdict;

pub use archive::{archive_and_replay, archive_name};
pub use explain::explain;
pub use plan::{Plan, Provenance};
pub use protocol::{Frozen, Pilot, Protocol, ProtocolArm};
pub use results::{
    RESULTS_SCHEMA, identity_of, plan_json, results_identity, results_json, run_identity,
};
pub use sweep::{Sweep, run_corpus, sweep};
pub use verdict::verdict;
