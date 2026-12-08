//! The verdict a set of sweeps supports against the declared truth.

use super::sweep::Sweep;
use crate::truth::Truth;

pub(super) fn declared_axis(
    model: &aporia_ir::Model,
    region: &crate::truth::Declared,
) -> Option<usize> {
    let (name, _) = region.axes.first()?;
    model.param(name).map(|p| p as usize)
}

/// Does this band straddle the declared span on any axis the region constrains?
///
/// Overlap, not containment: a band is `[lo, hi]` along one axis while a region names a span on
/// another, and the claim being made is "the atlas saw a transition where the fault is", which is true
/// when the two intervals meet. `aporia_boundary::Band::contains` answers a different question — is
/// this *value* inside this band — and is used by that crate's own tests, not by this metric.
pub(super) fn band_covers(band: &aporia_boundary::Band, region: &crate::truth::Declared) -> bool {
    region
        .axes
        .iter()
        .any(|(_, [lo, hi])| band.facing[1] >= *lo && band.facing[0] <= *hi)
}

/// What the measurements say, as text a person can read in a terminal.
///
/// The subject of the sentence is the adaptive arm and everything else in the plan is a baseline,
/// which is what E1 asks. Arms are discovered from the sweeps rather than listed here, because a
/// comparison whose participant list is written by the printer rather than by the plan is a
/// comparison that quietly changes when the plan grows.
#[must_use]
pub fn verdict(sweeps: &[Sweep], truth_of: &dyn Fn(&str) -> Option<Truth>) -> String {
    use std::fmt::Write as _;
    const SUBJECT: &str = "adaptive";
    let mut out = String::new();
    let mut wins = 0u32;
    let mut losses = 0u32;
    let mut ties = 0u32;
    for entry in sweeps
        .iter()
        .map(|s| s.entry.clone())
        .collect::<std::collections::HashSet<_>>()
    {
        let Some(truth) = truth_of(&entry) else {
            continue;
        };
        if truth.control || truth.regions.is_empty() {
            continue;
        }
        // Minimum over the seeds that resolved, not over `Option` values: `Some(320).min(None)` is
        // `None`, so a strategy that worked on two of three seeds was being reported as unresolved
        // beside a baseline that never worked at all. The seed counts are printed because "1 of 3
        // at 320" and "3 of 3 at 320" are not the same evidence.
        let best = |name: &str| {
            let group: Vec<&Sweep> = sweeps
                .iter()
                .filter(|s| s.entry == entry && s.strategy == name)
                .collect();
            let resolved = group.iter().filter(|s| s.localised_at.is_some()).count();
            let at = group.iter().filter_map(|s| s.localised_at).min();
            (at, resolved, group.len())
        };
        let (adaptive, a_ok, a_n) = best(SUBJECT);
        // Every arm this plan actually measured, named by the sweeps rather than by a list written
        // here. The three names this function used to hard-code are how a fourth arm would have been
        // dropped from the sentence the README quotes — quietly, with the tally still reading right.
        let mut arms: Vec<&'static str> = sweeps
            .iter()
            .filter(|s| s.entry == entry)
            .map(|s| s.strategy)
            .collect();
        arms.sort_unstable();
        arms.dedup();
        if a_n == 0 {
            let _ = writeln!(
                out,
                "{entry}: no {SUBJECT} arm in this plan; measured {}",
                arms.join(", ")
            );
            continue;
        }
        let others: Vec<&'static str> = arms.into_iter().filter(|a| *a != SUBJECT).collect();
        let baseline = others.iter().filter_map(|a| best(a).0).min();
        let detail = others
            .iter()
            .map(|a| {
                let (at, ok, n) = best(a);
                format!("{a} {at:?} ({ok}/{n})")
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let _ = writeln!(
            out,
            "{entry}: {SUBJECT} {adaptive:?} ({a_ok}/{a_n}) | baseline {baseline:?} | {detail}"
        );
        match (adaptive, baseline) {
            (None, None) => {
                let _ = writeln!(
                    out,
                    "    nothing localised every declared region in the ladder"
                );
                ties += 1;
            }
            (Some(_), None) => {
                let _ = writeln!(
                    out,
                    "    adaptive resolved within the ladder, neither baseline did"
                );
                wins += 1;
            }
            (None, Some(_)) => {
                let _ = writeln!(out, "    a baseline resolved and adaptive did not");
                losses += 1;
            }
            (Some(a), Some(b)) => match a.cmp(&b) {
                std::cmp::Ordering::Less => wins += 1,
                std::cmp::Ordering::Greater => losses += 1,
                std::cmp::Ordering::Equal => ties += 1,
            },
        }
    }
    let _ = writeln!(
        out,
        "adaptive better on {wins} entries, worse on {losses}, equal or unresolved on {ties}"
    );
    out
}
