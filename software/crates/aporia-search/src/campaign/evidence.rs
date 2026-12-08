//! Evidence plumbing for the retrospective stage: subsets of the records, per-point evidence and the
//! credit each round earned.

use super::acquire::axis_width;
use super::outcome::Decision;
use crate::plan::Acquisition;
use aporia_boundary::{Atlas, Label};
use aporia_evidence::{Evidence, EvidenceSet};
use aporia_ir::Model;
use aporia_properties::{Probes, constraints, divergence, numerical, sensitivity};
use aporia_runtime::observe::Records;

pub(super) fn subset_records(records: &Records, ids: &[u64]) -> Records {
    let mut out = Records::new();
    for id in ids {
        if let Some(o) = records.by_id(*id) {
            out.push(o.clone());
        }
    }
    out
}

pub(super) fn subset_probes(probes: &Probes, ids: &[u64]) -> Probes {
    let keep: Vec<usize> = probes
        .pairs
        .iter()
        .enumerate()
        .filter(|(_, p)| ids.contains(&p.base) || ids.contains(&p.perturbed))
        .map(|(i, _)| i)
        .collect();
    Probes {
        pairs: keep.iter().map(|i| probes.pairs[*i]).collect(),
        kinds: keep.iter().map(|i| probes.kinds[*i]).collect(),
        axis_step: probes.axis_step.clone(),
        swaps: probes.swaps.clone(),
    }
}

pub(super) fn channels_mask(items: &[Evidence]) -> u8 {
    items
        .iter()
        .fold(0u8, |acc, e| acc | (1 << e.channel.index() as u8))
}

pub(super) fn retrospective(
    model: &Model,
    records: &Records,
    probes: &Probes,
    numerical_pairs: &[(u64, Vec<f64>)],
) -> Vec<EvidenceSet> {
    let mut pointwise = EvidenceSet::new();
    for o in &records.items {
        pointwise.extend(constraints(model, o));
        pointwise.extend(divergence(model, o));
    }
    let mut relational = EvidenceSet::new();
    relational.extend(aporia_properties::relations(model, records, probes));
    let mut inferred = EvidenceSet::new();
    inferred.extend(aporia_properties::inferred_patterns(model, records, probes));
    let mut sens = EvidenceSet::new();
    sens.extend(sensitivity(records, probes));
    let mut num = EvidenceSet::new();
    for (id, reduced) in numerical_pairs {
        let Some(base) = records.by_id(*id) else {
            continue;
        };
        num.extend(numerical(
            model,
            &[*id, base.id + 1_000_000],
            &base.y,
            reduced,
        ));
    }
    [pointwise, relational, inferred, sens, num]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect()
}

pub(super) fn own_evidence(sets: &[EvidenceSet], id: u64) -> Vec<Evidence> {
    let mut out = Vec::new();
    for s in sets {
        for e in &s.items {
            if e.observations.contains(&id) {
                out.push(e.clone());
            }
        }
    }
    out
}

/// Credit every round since the last refinement with the information the atlas gained in between.
///
/// Crude on purpose: newly suspicious cells, tightened bands and newly resolved volume, all of which
/// a reader can recompute from the recorded atlas. A subtler credit would be harder to argue about
/// in a paper and easier to get quietly wrong.
pub(super) fn credit_rounds(
    acquisition: &mut Acquisition,
    decisions: &mut [Decision],
    atlas: &Atlas,
    model: &Model,
    marker: &mut usize,
) {
    let suspicious = atlas
        .leaf_ids()
        .iter()
        .filter(|id| {
            atlas
                .cell(**id)
                .is_some_and(|c| c.label == Label::Suspicious)
        })
        .count() as f64;
    let tightness: f64 = atlas
        .bands()
        .iter()
        .map(|b| 1.0 / (1.0 + b.width() / axis_width(model, b.axis as usize)))
        .sum();
    // `credit`, not `resolved`: the withheld state is a claim about certification and must not become a
    // signal that changes where the search goes next. See [`aporia_boundary::Coverage::credit`].
    let resolved = atlas.coverage().credit();
    let gain = suspicious * 0.2 + tightness * 0.5 + resolved;
    let from = *marker;
    let window = decisions.len() - from;
    if window == 0 {
        return;
    }
    let per = gain / window as f64;
    for d in &mut decisions[from..] {
        d.gain = per;
        acquisition.credit(d.family, per);
    }
    *marker = decisions.len();
}

/// The subject keys that say what a finding is *about*: the claims loud enough to have made the cell
/// suspicious. Two findings that agree on the evaluation and disagree on this are different faults.
pub(super) fn signature(items: &[Evidence]) -> Vec<String> {
    let mut keys: Vec<String> = items
        .iter()
        .filter(|e| e.strength >= 0.5)
        .map(|e| format!("{}|{}", e.channel.code(), e.subject.key()))
        .collect();
    keys.sort();
    keys.dedup();
    keys
}
