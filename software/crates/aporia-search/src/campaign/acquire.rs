//! Acquisition: where the next point goes, and the perturbations that measure behaviour around it.

use crate::plan::{Acquisition, Family, to_parameters};
use aporia_boundary::{Atlas, Label};
use aporia_ir::Model;
use aporia_numerics::Rng;

/// Place one point, returning it in the model's own units and in the unit coordinates that produced
/// it. The second half exists for the level-set arm: a bracket is a distance, and a distance measured
/// across two declared ranges of different sizes only means something after both axes sit on [0, 1].
pub(super) fn choose_point(
    model: &Model,
    atlas: &Atlas,
    family: Family,
    acquisition: &mut Acquisition,
    rng: &mut Rng,
    frontier: &mut Frontier,
) -> (Vec<f64>, Vec<f64>) {
    let dims = model.params.len();
    match family {
        Family::Random | Family::Sensitivity => {
            let unit: Vec<f64> = (0..dims).map(|_| rng.next_f64()).collect();
            (to_parameters(model, &unit), unit)
        }
        Family::Coverage => {
            let unit = acquisition.next_unit(dims);
            (to_parameters(model, &unit), unit)
        }
        Family::LevelSet => {
            let unit = match frontier.cut(atlas) {
                Some(unit) => unit,
                // Nothing straddles the level yet, or every mixed leaf has already been cut at its
                // current resolution, so the run places a designed-experiment point instead: cover the
                // domain until there is a bracket worth cutting.
                None => acquisition.next_unit(dims),
            };
            (to_parameters(model, &unit), unit)
        }
        other => {
            let Some(cell) = target_cell(atlas, other) else {
                // Nothing to target yet, so the first rounds are necessarily coarse.
                let unit: Vec<f64> = (0..dims).map(|_| rng.next_f64()).collect();
                return (to_parameters(model, &unit), unit);
            };
            let root = atlas.root().clone();
            let unit: Vec<f64> = (0..dims)
                .map(|axis| {
                    let [lo, hi] = cell.bounds[axis];
                    let [rlo, rhi] = root.bounds[axis];
                    let span = rhi - rlo;
                    if span <= 0.0 {
                        return 0.5;
                    }
                    // Stay away from the cell faces so the point lands where it is meant to land and
                    // a repeat of the same coordinate is unlikely.
                    let inset = (hi - lo) * 0.15;
                    ((lo + inset) - rlo) / span
                        + ((hi - inset) - (lo + inset)) / span * rng.next_f64()
                })
                .collect();
            (to_parameters(model, &unit), unit)
        }
    }
}

/// The inputs of a point, and where in `[0, 1]^n` they come from.
type Drawn = (Vec<f64>, Vec<f64>);

/// Draws from the place that was asked for, and from the whole domain, before it is given up.
const DRAWS_THERE: usize = 64;
const DRAWS_ANYWHERE: usize = 100_000;

/// A point that meets the model's assumptions. The one that was asked for first, and if there is none where it
/// was looked for, one from anywhere. `refused` counts the others.
pub(super) fn meeting(
    model: &Model,
    rng: &mut Rng,
    refused: &mut u64,
    draw: &mut dyn FnMut(&mut Rng) -> Drawn,
) -> Option<Drawn> {
    for attempt in 0..DRAWS_THERE + DRAWS_ANYWHERE {
        let (x, unit) = if attempt < DRAWS_THERE {
            draw(rng)
        } else {
            let unit: Vec<f64> = model.params.iter().map(|_| rng.next_f64()).collect();
            (to_parameters(model, &unit), unit)
        };
        if aporia_runtime::meets(model, &x) {
            return Some((x, unit));
        }
        *refused += 1;
    }
    None
}

/// A bracket this narrow, in unit coordinates, is settled: cutting it again would place a point the
/// atlas cannot distinguish from one it already has.
pub(super) const BRACKET_FLOOR: f64 = 1e-6;

/// A base point the level-set arm placed, and the level it read there.
pub(super) struct Placed {
    pub(super) x: Vec<f64>,
    /// The unit coordinates the point came from, kept so a bracket's length is comparable across axes.
    pub(super) unit: Vec<f64>,
    /// `None` where the model declares nothing this point sits on a side of. Such a point takes no part
    /// in a bracket: it is not evidence about a level, and treating the absence of a reading as a
    /// reading is the mistake that made the old atlas call an unvisited slot a zero.
    pub(super) level: Option<f64>,
}

/// The level-set arm's own steering state: the base points it placed and the level each one read.
#[derive(Default)]
pub(super) struct Frontier {
    pub(super) placed: Vec<Placed>,
}

impl Frontier {
    /// The next cut of APORIA's level-set baseline: the midpoint of the *widest* straddling bracket
    /// inside the coarsest atlas leaf that holds both sides of the level.
    ///
    /// Both halves of that rule are load-bearing, and getting them right was a measurement rather than
    /// an argument. Version one took the *tightest* bracket in the coarsest leaf, which on any model
    /// whose two edges still live in one leaf spends the whole budget halving whichever edge it reached
    /// first and never mentions the other; marking each leaf as cut once fixed the spread and lost the
    /// tightening. Widest-first is what does both: a cut replaces one gap with two shorter ones, so the
    /// frontier's widest open gap shrinks over the run, and where a model has two crossings the two
    /// sides take turns because each is the widest gap at some point in the sequence.
    ///
    /// The leaf enters because a bracket is only a statement about a boundary if it is local. Taking
    /// the coarsest leaf with both signs puts the next point where the boundary is least resolved, which
    /// is the same reason the atlas exists at all.
    ///
    /// `None` is an answer, not a failure: no leaf holds both sides of the declared level. That is true
    /// at the start of every run and permanently true on a model whose rules never change sign, and the
    /// caller covers the domain in that case rather than inventing a boundary to cut.
    fn cut(&mut self, atlas: &Atlas) -> Option<Vec<f64>> {
        use std::collections::BTreeMap;
        let mut by_cell: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (i, p) in self.placed.iter().enumerate() {
            if p.level.is_some() {
                by_cell.entry(atlas.locate(&p.x)).or_default().push(i);
            }
        }
        let root = atlas.root().clone();
        let mut best: Option<(f64, u32, usize, usize)> = None;
        for (cell, idxs) in by_cell {
            let Some(size) = atlas.cell(cell).map(|c| c.relative_size(&root)) else {
                continue;
            };
            let mut pair: Option<(usize, usize, f64)> = None;
            for (ai, a) in idxs.iter().enumerate() {
                for b in &idxs[ai + 1..] {
                    let (Some(la), Some(lb)) = (self.placed[*a].level, self.placed[*b].level)
                    else {
                        continue;
                    };
                    if (la < 0.0) == (lb < 0.0) {
                        continue; // both on the same side, so nothing is bracketed between them
                    }
                    let gap: f64 = self.placed[*a]
                        .unit
                        .iter()
                        .zip(&self.placed[*b].unit)
                        .map(|(u, v)| (u - v) * (u - v))
                        .sum();
                    if gap <= BRACKET_FLOOR * BRACKET_FLOOR {
                        continue;
                    }
                    if pair.is_none_or(|(_, _, g)| gap > g) {
                        pair = Some((*a, *b, gap));
                    }
                }
            }
            let Some((a, b, _)) = pair else { continue };
            // Coarsest leaf wins, and a tie goes to the lower cell id because this loop is keyed by it.
            if best.is_none_or(|(bs, _, _, _)| size > bs) {
                best = Some((size, cell, a, b));
            }
        }
        let (_, _cell, a, b) = best?;
        Some(
            self.placed[a]
                .unit
                .iter()
                .zip(&self.placed[b].unit)
                .map(|(u, v)| (u + v) / 2.0)
                .collect(),
        )
    }
}

pub(super) fn target_cell(atlas: &Atlas, family: Family) -> Option<aporia_boundary::Cell> {
    let known: Vec<u32> = atlas
        .leaf_ids()
        .iter()
        .copied()
        .filter(|id| atlas.cell(*id).is_some_and(|c| c.samples > 0))
        .collect();
    let better = |a: u32, b: u32| {
        rank(atlas, a)
            .partial_cmp(&rank(atlas, b))
            .unwrap_or(std::cmp::Ordering::Equal)
    };
    let pick = match family {
        Family::Boundary => known
            .iter()
            .copied()
            .filter(|id| atlas.cell(*id).is_some_and(|c| c.label != Label::Unknown))
            .max_by(|a, b| better(*a, *b)),
        Family::Uncertainty => known
            .iter()
            .copied()
            .min_by_key(|id| atlas.cell(*id).map_or(0, |c| c.samples)),
        Family::Contradiction => known
            .iter()
            .copied()
            .filter(|id| atlas.cell(*id).is_some_and(|c| c.channels.count_ones() > 1))
            .max_by(|a, b| better(*a, *b)),
        Family::Sensitivity => known.iter().copied().max_by(|a, b| {
            atlas
                .cell(*a)
                .map_or(0.0, |c| c.risk_max)
                .partial_cmp(&atlas.cell(*b).map_or(0.0, |c| c.risk_max))
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        _ => None,
    };
    pick.and_then(|id| atlas.cell(id).cloned())
}

pub(super) fn rank(atlas: &Atlas, id: u32) -> f64 {
    atlas.cell(id).map_or(0.0, |c| c.risk_max + c.mean_risk())
}

/// A perturbed point along one axis, plus the relative step actually used. A slope without its
/// denominator is not a number anyone can check, so the step is returned rather than assumed.
///
/// On a discrete axis the neighbour has to be a value the model *declares*. `base + width*1e-4`
/// between two choices is a point the model never offered, and it used to be evaluated, recorded
/// and filed into the atlas as if it were real evidence about a branch that cannot be taken; the
/// relative step is then the gap between two adjacent choices, which is what a reader needs to know
/// about a discrete perturbation -- it is large, and it is the only honest size.
#[must_use]
pub fn perturb(model: &Model, x: &[f64], axis: usize) -> Option<(Vec<f64>, f64)> {
    use aporia_ir::Domain;
    let p = model.params.get(axis)?;
    let mut y = x.to_vec();
    let base = y[axis];
    if let Domain::Choices(values) = &p.domain {
        let width = values.last()?.to_owned() - values.first()?.to_owned();
        if values.len() < 2 || width <= 0.0 || !width.is_finite() {
            return None;
        }
        let at = choice_index(values, base)?;
        // Move to a declared neighbour: down when there is one below, otherwise up. Deterministic,
        // and it never invents a value between two branches.
        let moved = if at > 0 { at - 1 } else { at + 1 };
        let value = values.get(moved)?.to_owned();
        y[axis] = value;
        return Some((y, ((value - base).abs() / width).abs()));
    }
    let (lo, hi) = match &p.domain {
        Domain::Interval { lo, hi } => (*lo, *hi),
        Domain::Choices(_) => return None,
    };
    let width = hi - lo;
    if !width.is_finite() || width <= 0.0 {
        return None;
    }
    let step = width * 1e-4;
    // Move away from the nearer bound so a probe never leaves the domain.
    let delta = if base - lo < step {
        step
    } else if hi - base < step {
        -step
    } else {
        step
    };
    y[axis] = base + delta;
    Some((y, (delta / width).abs()))
}

/// Which declared choice a value sits on, by nearest neighbour: a point the campaign holds for a
/// discrete axis is one of these, and if it is not, the axis was never sampled honestly.
pub(super) fn choice_index(values: &[f64], value: f64) -> Option<usize> {
    let mut best: Option<(usize, f64)> = None;
    for (at, v) in values.iter().enumerate() {
        let distance = (v - value).abs();
        if best.is_none_or(|(_, closest)| distance < closest) {
            best = Some((at, distance));
        }
    }
    best.map(|(at, _)| at)
}

/// The interval a parameter is declared over, if it has one. A discrete choice set has no
/// interchangeable coordinates, so a symmetry across it is not testable by swapping values.
pub(super) fn domain_of(model: &Model, param: u16) -> Option<(f64, f64)> {
    use aporia_ir::Domain;
    match &model.params.get(param as usize)?.domain {
        Domain::Interval { lo, hi } => Some((*lo, *hi)),
        Domain::Choices(_) => None,
    }
}

pub(super) fn axis_width(model: &Model, axis: usize) -> f64 {
    use aporia_ir::Domain;
    model.params.get(axis).map_or(1.0, |p| match &p.domain {
        Domain::Interval { lo, hi } => (hi - lo).max(1e-12),
        Domain::Choices(v) if v.len() > 1 => v[v.len() - 1] - v[0],
        // A single choice, or none, has no extent to normalise against.
        Domain::Choices(_) => 1.0,
    })
}
