//! A readable account of one run: why it found what it found.

use super::plan::Plan;
use super::verdict::{band_covers, declared_axis};
use crate::corpus::Entry;
use aporia_search::{Strategy, run};

/// One run, opened up: what the atlas decided, what the bands said, and where the risk landed.
///
/// The summary table is the public artefact; this is the tool that finds out *why* a strategy did
/// or did not localise something, which is the difference between reporting a result and
/// understanding it.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "a report is a sequence of sections printed in order"
)]
pub fn explain(entry: &Entry, plan: &Plan, strategy: Strategy, seed: u64) -> Option<String> {
    use std::fmt::Write as _;
    let model = entry.model.as_ref()?;
    let budget = *plan.budgets.last().unwrap_or(&200);
    let cfg = plan.config(strategy, budget, seed);
    let silenced_mask = cfg.silenced;
    let trust = cfg.trust();
    let campaign = run(model, cfg);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{}  strategy {strategy:?}  budget {budget}  seed {seed}",
        entry.id()
    );
    // Which rule decided what this run was allowed to call trusted, named even when it is the one that
    // has always been in force: `explain` exists to answer why a label came out the way it did, and
    // the rule is the first thing a reader would have to assume without it.
    let _ = writeln!(out, "trust rule: {}", trust.name());
    // The scale axis, named together with the number it acts on for the same reason: a quiet coarse
    // leaf may have been left alone by a rule that is off, or reached and withheld by a rule that is
    // on, and without the bar in front of the reader those two runs explain identically. E1.5 adds the
    // criterion to that sentence because a leaf can be withheld for two different reasons — being
    // large, or being thinly measured — and an arm is defined by which one it asked. Naming only the
    // size bar would explain a density arm as if it had been a size arm.
    let acts_on = match plan.certify {
        aporia_boundary::Certify::Size => format!(
            "{} on leaf size: nothing coarser than {:.8} of the domain",
            plan.certify.name(),
            plan.certify_share
        ),
        aporia_boundary::Certify::Density => format!(
            "{} on evidence density: nothing holding fewer than {:.0} evaluations per domain volume",
            plan.certify.name(),
            plan.certify_density
        ),
    };
    let _ = writeln!(
        out,
        "resolution rule: {}, certifying under {}",
        plan.resolution.name(),
        acts_on,
    );
    let coverage = campaign.atlas.coverage();
    let policy = campaign.atlas.policy();
    let coarse_certified: f64 = campaign
        .atlas
        .leaf_ids()
        .iter()
        .filter_map(|id| campaign.atlas.cell(*id))
        .filter(|c| c.label == aporia_boundary::Label::Trusted && policy.coarse(c))
        .map(|c| c.relative_size(campaign.atlas.root()))
        .sum();
    let _ = writeln!(
        out,
        "cells {} ({} leaves), suspicious {:.4} of the domain, trusted {:.4}, unknown {:.4}, \
         provisional {:.4}, trusted-but-coarser {:.4}, trusted-but-thinly-measured {:.4}",
        coverage.cells,
        campaign.atlas.leaf_ids().len(),
        coverage.suspicious,
        coverage.trusted,
        coverage.unknown,
        coverage.provisional,
        coarse_certified,
        campaign
            .atlas
            .leaf_ids()
            .iter()
            .filter_map(|id| campaign.atlas.cell(*id))
            .filter(|c| c.label == aporia_boundary::Label::Trusted && policy.thinly_measured(c))
            .map(|c| c.relative_size(campaign.atlas.root()))
            .sum::<f64>()
    );
    let _ = writeln!(
        out,
        "non-finite readings in leaves {} — what {} has to work on, and the reason a label that moved \
         under a non-finite rule was moved by it or by something else",
        campaign.atlas.non_finite_readings(),
        trust.name()
    );
    let _ = writeln!(
        out,
        "evaluations {}  instruction steps {}",
        campaign.evaluations, campaign.instruction_steps
    );
    // The extra executions a campaign paid for have to be visible or the config lines are just
    // intentions: `symmetric_every 1` says the rate was set, the swap count says the swaps ran.
    let _ = writeln!(
        out,
        "probes: {} perturbation pairs, {} symmetry swaps",
        campaign.probes.pairs.len(),
        campaign.probes.swaps.len()
    );
    // What each channel did on this run, and — when this is an ablation arm — what was withheld.
    // The census is the question an ablation exists to answer, so an explain without it would
    // print every other number and omit the one the arm was built to vary.
    let silenced: Vec<&str> = aporia_evidence::Channel::ALL
        .into_iter()
        .filter(|c| silenced_mask & (1 << c.index()) != 0)
        .map(aporia_evidence::Channel::name)
        .collect();
    if !silenced.is_empty() {
        let _ = writeln!(out, "ablation: silenced {}", silenced.join(", "));
    }
    let census = crate::metrics::Census::of(&campaign);
    for c in &census.channels {
        let _ = writeln!(
            out,
            "channel {:<12} applied {:>5}  computed {:>5}  readings {:>5}  strong {:>5}  \
             findings {:>3}  {}",
            c.channel.name(),
            c.applied,
            c.computed,
            c.readings,
            c.strong,
            c.findings,
            if c.silenced { "silenced" } else { "" }
        );
    }
    let _ = writeln!(
        out,
        "calibration fitted: {}",
        campaign.calibrator.describe()
    );
    let bands = campaign.atlas.bands();
    let _ = writeln!(out, "bands: {}", bands.len());
    for b in &bands {
        let _ = writeln!(
            out,
            "  axis {} span [{}, {}] facing [{}, {}] width {:.6}",
            b.axis,
            b.lo,
            b.hi,
            b.facing[0],
            b.facing[1],
            b.hi - b.lo
        );
    }
    for region in &entry.truth.regions {
        let fraction = entry.truth.volume_fraction(model, region);
        let detected = if let Some(at) = declared_axis(model, region) {
            bands
                .iter()
                .any(|b| b.axis as usize == at && band_covers(b, region))
        } else {
            false
        };
        let _ = writeln!(
            out,
            "declared region {:?} is {:.6} of the space, band on its boundary: {}",
            region.axes,
            fraction,
            if detected { "yes" } else { "no" }
        );
    }
    // The decomposition, measured by the same function that writes it into a results row. Printed
    // here rather than recomputed, because an `explain` that derived its own copy of a metric would
    // be a second definition of it, and the whole point of the four columns is that there is one.
    let outcome = crate::metrics::Outcome::measure(entry, &campaign, 0, strategy, budget);
    let _ = writeln!(
        out,
        "region decomposition: the declared regions cover {:.6} of the space, of which the partition \
         leaves certified {:.6}, unknown {:.6}, suspicious {:.6}, provisional {:.6} — certified reads \
         {:.6} to the best single region it lies in",
        outcome.declared_union_volume,
        outcome.trusted_over_true_union.unwrap_or(f64::NAN),
        outcome.unknown_over_true.unwrap_or(f64::NAN),
        outcome.suspicious_over_true.unwrap_or(f64::NAN),
        outcome.provisional_over_true.unwrap_or(f64::NAN),
        outcome.trusted_over_true,
    );
    if outcome.region_overlap_refusals > 0 {
        let _ = writeln!(
            out,
            "{} leaves refused a region overlap, so the four columns above state nothing",
            outcome.region_overlap_refusals
        );
    }
    let _ = writeln!(out, "findings: {}", campaign.findings.len());
    for f in campaign.findings.iter().take(6) {
        let _ = writeln!(
            out,
            "  cell {} bounds {:?} online {:.3} final {:.3} samples {}",
            f.cell, f.bounds, f.online_risk, f.final_risk, f.samples
        );
        // The channels behind the first few findings, because "why is this suspicious" is the only
        // question that turns a bad result into a fixed one.
        for e in f.evidence.iter().take(6) {
            let _ = writeln!(
                out,
                "    {:<12} {:<18} magnitude {:>10.4} strength {:.3}  {}",
                e.channel.name(),
                e.subject.key(),
                e.magnitude,
                e.strength,
                e.detail
            );
        }
    }
    let mut buckets = [0u32; 10];
    for r in &campaign.final_risk {
        let i = (r.clamp(0.0, 0.999) * 10.0) as usize;
        buckets[i] += 1;
    }
    let _ = writeln!(out, "final risk histogram: {buckets:?}");
    let mut online = [0u32; 10];
    for r in &campaign.online_risk {
        let i = (r.clamp(0.0, 0.999) * 10.0) as usize;
        online[i] += 1;
    }
    let _ = writeln!(out, "online risk histogram: {online:?}");
    let _ = writeln!(out, "decisions by family:");
    let mut counts: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
    for d in &campaign.decisions {
        *counts.entry(format!("{:?}", d.family)).or_insert(0) += 1;
    }
    for (family, n) in counts {
        let _ = writeln!(out, "  {family:<14} {n}");
    }
    Some(out)
}
