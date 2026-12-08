//! Turning cells and evidence into the findings a report lists, merged where they abut.

use super::evidence::{own_evidence, signature};
use super::outcome::Finding;
use aporia_boundary::{Atlas, FACE_EPS, Label};
use aporia_evidence::{Calibrator, EvidenceSet};
use aporia_runtime::observe::Records;

/// Merge findings that describe one region rather than one cell.
///
/// Leaves of a bisection tile the space, so a single fault covering a quarter of the domain produces
/// hundreds of suspicious cells and — measured — 0.677 of all findings on a run re-described a region
/// the report had already given. That is not a discovery rate, it is a tiling artifact, and it made
/// the count of findings a cost rather than a conclusion.
///
/// Two findings merge when they carry the same signature (the same loud claims) and their boxes
/// abut along exactly one axis while agreeing on every other, which is precisely the condition for
/// the union to still be a box. A finding that covers an L-shape would be a bounds list describing a
/// region nothing measured, so it is left as two findings.
///
/// The constituent cells are kept, because a merged report must still be checkable against the
/// evaluations it came from: `cells` names every leaf folded in, `cell` and the risk fields stay the
/// worst constituent's, and `samples` is the sum, so a reader can see how many executions a merged
/// claim rests on.
pub(super) fn merge_findings(mut findings: Vec<Finding>) -> Vec<Finding> {
    loop {
        let mut merge = None;
        'outer: for i in 0..findings.len() {
            for j in (i + 1)..findings.len() {
                if findings[i].signature != findings[j].signature {
                    continue;
                }
                if let Some(union) = abutting_union(&findings[i].bounds, &findings[j].bounds) {
                    merge = Some((i, j, union));
                    break 'outer;
                }
            }
        }
        let Some((i, j, union)) = merge else { break };
        let (a, b) = (findings.remove(i), findings.remove(j - 1));
        let worst_first = a.final_risk >= b.final_risk;
        let (mut keep, other) = if worst_first { (a, b) } else { (b, a) };
        keep.bounds = union;
        keep.samples += other.samples;
        keep.cells.extend(other.cells);
        keep.cells.push(other.cell);
        keep.cells.sort_unstable();
        keep.cells.dedup();
        findings.push(keep);
    }
    findings
}

/// The box two cells form when they abut on one axis and coincide on all the others, if they do.
pub(super) fn abutting_union(a: &[[f64; 2]], b: &[[f64; 2]]) -> Option<Vec<[f64; 2]>> {
    if a.len() != b.len() {
        return None;
    }
    let mut touches = 0;
    let mut out = Vec::with_capacity(a.len());
    for k in 0..a.len() {
        let ([lo0, hi0], [lo1, hi1]) = (a[k], b[k]);
        let same = (lo0 - lo1).abs() <= FACE_EPS && (hi0 - hi1).abs() <= FACE_EPS;
        let abuts = (hi0 - lo1).abs() <= FACE_EPS || (hi1 - lo0).abs() <= FACE_EPS;
        if same {
            out.push([lo0, hi0]);
        } else if abuts {
            out.push([lo0.min(lo1), hi0.max(hi1)]);
            touches += 1;
        } else {
            return None;
        }
    }
    (touches == 1).then_some(out)
}

pub(super) fn collect_findings(
    atlas: &Atlas,
    records: &Records,
    sets: &[EvidenceSet],
    final_risk: &[f64],
    online_risk: &[f64],
    calibrator: &Calibrator,
) -> Vec<Finding> {
    let mut out = Vec::new();
    for id in atlas.leaf_ids() {
        let Some(cell) = atlas.cell(*id) else {
            continue;
        };
        if cell.label != Label::Suspicious {
            continue;
        }
        let mut best: Option<(usize, f64)> = None;
        for (i, o) in records.items.iter().enumerate() {
            if !cell.contains(&o.x) {
                continue;
            }
            let r = final_risk.get(i).copied().unwrap_or(0.0);
            if best.is_none_or(|(_, br)| r > br) {
                best = Some((i, r));
            }
        }
        let Some((index, risk)) = best else { continue };
        let obs = &records.items[index];
        let mut items = own_evidence(sets, obs.id);
        calibrator.apply(&mut items);
        let online = online_risk.get(index).copied().unwrap_or(0.0);
        out.push(Finding {
            cell: *id,
            cells: vec![*id],
            signature: signature(&items),
            bounds: cell.bounds.clone(),
            representative: obs.x.clone(),
            observation: obs.id,
            online_risk: online,
            final_risk: risk,
            samples: cell.samples,
            evidence: items,
        });
    }
    let mut merged = merge_findings(out);
    merged.sort_by(|a, b| {
        b.final_risk
            .partial_cmp(&a.final_risk)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    merged
}
