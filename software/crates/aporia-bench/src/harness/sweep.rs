//! The budget sweep: the smallest budget at which each strategy manages what an entry declares.

use super::archive::{archive_and_replay, archive_name};
use super::plan::Plan;
use crate::corpus::Entry;
use crate::metrics::Outcome;
use aporia_search::{Strategy, run_with};
use aporia_store::Json;
use std::time::Instant;

/// The result of one (entry, strategy, seed) sweep.
#[derive(Clone, Debug)]
pub struct Sweep {
    pub entry: String,
    pub strategy: &'static str,
    pub seed: u64,
    pub outcomes: Vec<Outcome>,
    /// Smallest budget at which some suspicious cell touched a declared region.
    pub detected_at: Option<u64>,
    /// Smallest budget at which every declared region was inside a mostly-justified suspicious cell.
    pub localised_at: Option<u64>,
    /// For a control: the smallest budget at which it stayed entirely free of suspicion.
    pub clean_at: Option<u64>,
    /// For a control: total suspicious volume at the largest budget, which is the false positive.
    pub control_suspicion: Option<f64>,
    /// `(reproduced, matched, total)` from writing this run to an archive and replaying it. Only
    /// the largest budget is archived, because that is the run a report would quote.
    pub replay: Option<(bool, u64, u64)>,
    pub replay_error: Option<String>,
}

/// Run one entry under every strategy and budget in the plan.
#[must_use]
pub fn sweep(entry: &Entry, plan: &Plan, seed: u64, strategy: Strategy) -> Option<Sweep> {
    let model = entry.model.as_ref()?;
    // The path this sweep executes the model on, named in one place because three consumers have to
    // agree on it: the campaign that finds the region, the minimiser that shrinks the finding it
    // reports, and the archive that says afterwards which arithmetic produced which number. Passing
    // it down is what makes "the same computation was re-run" a fact of the code rather than of habit.
    let mut engine = aporia_runtime::Interp;
    let mut outcomes = Vec::new();
    let mut detected_at = None;
    let mut localised_at = None;
    let mut clean_at = None;
    let mut control_suspicion = None;
    for &budget in &plan.budgets {
        let cfg = plan.config(strategy, budget, seed);
        let started = Instant::now();
        let campaign = run_with(model, cfg, &mut engine);
        let wall_ms = started.elapsed().as_millis() as u64;
        let mut outcome = Outcome::measure(entry, &campaign, wall_ms, strategy, budget);
        outcome.seed = seed;
        if !entry.truth.control && !entry.truth.regions.is_empty() {
            if detected_at.is_none() && outcome.detected_regions > 0 {
                detected_at = Some(budget);
            }
            if localised_at.is_none() && outcome.localised_regions == outcome.declared_regions {
                localised_at = Some(budget);
            }
        } else if outcome.suspicious_volume > 0.0 {
            control_suspicion = Some(outcome.suspicious_volume);
            clean_at = None;
        } else if clean_at.is_none() {
            clean_at = Some(budget);
        }
        let archiving = Some(budget) == plan.budgets.last().copied()
            && Some(seed) == plan.seeds.first().copied()
            && !plan.archive_dir.as_os_str().is_empty();
        if archiving {
            // Named per entry, not per family: two entries in one family otherwise overwrite each
            // other's archive, and the point of keeping them is that a reported number can be
            // opened later. The ablated arm suffix exists for the same reason: E2's eleven arms
            // share entry, strategy and seed, and without it every arm would overwrite the
            // previous arm's archive — the last one standing would be the only one a reported
            // number could later be opened from. Canonical order (the enum's, not the flags'),
            // so `--ablate physical,behavioral` and `--ablate behavioral,physical` are the same
            // arm with the same directory.
            let dir = plan
                .archive_dir
                .join(archive_name(entry, plan, strategy, seed));
            // An archive is the bytes a reported number is later opened from, so replacing one is
            // worth a line. This is not a refusal because re-running a plan into the same directory
            // is a normal thing to do; it is a warning because it is also how a pilot's archive comes
            // to be gone by the time the full run needs it, and the two are told apart by which
            // directory each was asked to write.
            if dir.exists() {
                eprintln!("warning: replacing the existing archive {}", dir.display());
            }
            match archive_and_replay(entry, &campaign, plan, strategy, seed, &dir, &mut engine) {
                Ok(r) => {
                    outcome.replay = Some(r);
                }
                Err(e) => {
                    outcome.replay_error = Some(e);
                }
            }
        }
        // Minimising a counterexample costs evaluations of its own, so it runs only at the largest
        // budget: the description of the fault does not change with the search's sample count, but
        // paying for it five times would.
        if budget == *plan.budgets.last().unwrap_or(&0) {
            outcome.counterexamples = crate::metrics::counterexamples(
                entry,
                &campaign,
                plan.minimise_budget,
                &mut engine,
            );
        } else {
            outcome.counterexamples.clear();
        }
        outcomes.push(outcome);
    }
    // The archive is written for the largest budget only, so the sweep carries at most one.
    let replay = outcomes.iter().find_map(|o| o.replay);
    let replay_error = outcomes.iter().find_map(|o| o.replay_error.clone());
    Some(Sweep {
        entry: entry.id(),
        strategy: strategy.name(),
        seed,
        outcomes,
        detected_at,
        localised_at,
        clean_at,
        control_suspicion,
        replay,
        replay_error,
    })
}

/// Run the whole corpus. Entries that do not compile are reported as skipped rather than measured.
#[must_use]
pub fn run_corpus(entries: &[Entry], plan: &Plan) -> Vec<Sweep> {
    let mut out = Vec::new();
    for entry in entries {
        if crate::corpus::unmeasurable(entry).is_some() {
            // The same predicate `results_json` reports from, so an entry skipped here is an entry the
            // document says something about.
            continue;
        }
        for &seed in &plan.seeds {
            for &strategy in &plan.strategies {
                if let Some(sweep) = sweep(entry, plan, seed, strategy) {
                    out.push(sweep);
                }
            }
        }
    }
    out
}

impl Sweep {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("entry", Json::text(self.entry.clone())),
            ("strategy", Json::text(self.strategy)),
            ("seed", Json::count(self.seed)),
            (
                "detected_at_budget",
                self.detected_at.map_or(Json::Null, Json::count),
            ),
            (
                "localised_at_budget",
                self.localised_at.map_or(Json::Null, Json::count),
            ),
            (
                "clean_at_budget",
                self.clean_at.map_or(Json::Null, Json::count),
            ),
            (
                "control_suspicious_volume",
                self.control_suspicion.map_or(Json::Null, Json::number),
            ),
            (
                "replay",
                self.replay
                    .map_or(Json::Null, |(reproduced, matched, total)| {
                        Json::object(vec![
                            ("reproduced", Json::Bool(reproduced)),
                            ("matched", Json::count(matched)),
                            ("total", Json::count(total)),
                            (
                                "error",
                                self.replay_error.clone().map_or(Json::Null, Json::text),
                            ),
                        ])
                    }),
            ),
            (
                "outcomes",
                Json::Arr(self.outcomes.iter().map(Outcome::to_json).collect()),
            ),
        ])
    }

    /// One line per strategy for the console, in the order the plan lists budgets.
    #[must_use]
    pub fn row(&self) -> String {
        let fmt = |v: Option<u64>| v.map_or_else(|| "-".to_string(), |b| b.to_string());
        format!(
            "{:<34} {:<11} detect {:>6}  localise {:>6}  clean {:>6}  evals {:>6}  ms {:>7}",
            self.entry,
            self.strategy,
            fmt(self.detected_at),
            fmt(self.localised_at),
            fmt(self.clean_at),
            self.outcomes.last().map_or(0, |o| o.evaluations),
            self.outcomes.iter().map(|o| o.wall_ms).sum::<u64>(),
        )
    }
}
