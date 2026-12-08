//! The campaign: budgeted, evidence-driven exploration of a model's parameter space.
//!
//! Two stages, deliberately.
//!
//! **Online.** Each round places one point by the acquisition policy, evaluates it and — every
//! `probe_every` rounds — the axis perturbations needed to measure sensitivity and local
//! behaviour. That evidence produces the risk score steering the next round, so the adaptivity is
//! driven by several channels at once rather than by one violation flag.
//!
//! **Retrospective.** When the budget is spent, the whole record set is analysed again: declared
//! relations over all probe pairs, inferred patterns along every axis, and the recorded numerical
//! comparisons. Risks are recomputed from that.
//!
//! The split exists because the stages answer different questions. Steering needs a number now;
//! reporting needs the most defensible number available. Running only the second would leave the
//! search blind; running only the first would overstate what a mid-campaign estimate supports. Both
//! risks are kept per point, so a reader can see how far refinement moved the answer.
//!
//! Every evaluation — base points and probes alike — is charged against the budget, and one driver
//! runs all four strategies, so a difference between strategies is a difference in where points were
//! placed and nothing else. Atlas labels come from the online risk the search actually acted on;
//! findings are ranked by the retrospective risk. That asymmetry is intentional and is stated in the
//! report rather than hidden in a merged number.

mod acquire;
mod config;
mod driver;
mod evidence;
mod findings;
mod outcome;

pub use acquire::perturb;
pub use config::Config;
pub use driver::{run, run_with};
pub use outcome::{Campaign, Decision, Finding};

#[cfg(test)]
mod tests;
