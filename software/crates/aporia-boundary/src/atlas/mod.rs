//! The Trust Atlas as a data structure: an adaptive partition of the parameter space.
//!
//! The specification asks what a Trust Atlas should be in dimensions above three, and the answer
//! here is a recursive bisection of the parameter box. Three properties made it the right choice.
//!
//! It is labelable and printable in any dimension, because a cell is a box plus a small summary and
//! never a surface to draw. It refinement-locally: a cell that straddles a boundary is split and
//! its children are measured again, so resolution follows evidence instead of being fixed by a grid.
//! And it degenerates correctly: in one dimension it is an interval tree that reproduces a bisection
//! search, which is what lets the boundary-precision metric be checked against a known threshold.
//!
//! What it does not do is represent a curved boundary cheaply — a diagonal transition in 2D needs
//! many small cells. That is the cost of a representation that can be described in a CSV, and the
//! atlas records cell counts so the reader can see the cost rather than infer it.

mod cell;
mod label;
mod policy;
mod refine;
mod report;

pub use cell::{Cell, Point};
pub use label::{Certify, Label, Resolution, Trust};
pub use policy::Policy;
pub use report::{Band, Coverage, FACE_EPS};

use aporia_ir::{Domain, Model};

/// The atlas itself: a forest of cells, index 0 being the root.
#[derive(Clone, Debug)]
pub struct Atlas {
    pub cells: Vec<Cell>,
    /// Ids of cells that are leaves: no other cell lists them as a parent.
    pub leaves: Vec<u32>,
    policy: Policy,
    observations: u64,
    /// Measurements that fell inside no leaf, and so live on the root rather than in the partition.
    /// Counted because a point that cannot be placed is a fact about the run a reader is entitled to,
    /// and silent because until it was counted it was exactly how a third of a model's evaluations
    /// vanished from its own atlas. See [`Atlas::leaf_of`].
    unplaced: u32,
}

impl Atlas {
    /// Build the root cell from a model's declared domains.
    ///
    /// Every axis is bounded in the coordinates the points actually use, because the atlas is a
    /// partition of the parameter space and those coordinates are what the model is evaluated at, what
    /// the records store, what a finding's bounds report, and what a `truth.json` region declares. A
    /// discrete choice set is bounded by the extent of its values for the same reason: the sampler
    /// hands back an option, not an index, and bisecting a numeric interval that happens to be sampled
    /// discretely is still meaningful.
    #[must_use]
    pub fn new(model: &Model, policy: Policy) -> Self {
        let bounds = model
            .params
            .iter()
            .map(|p| match &p.domain {
                Domain::Interval { lo, hi } => [*lo, *hi],
                Domain::Choices(v) => {
                    let first = v.first().copied().unwrap_or(0.0);
                    [
                        v.iter().fold(first, |acc, x| acc.min(*x)),
                        v.iter().fold(first, |acc, x| acc.max(*x)),
                    ]
                }
            })
            .collect();
        let root = Cell {
            bounds,
            id: 0,
            depth: 0,
            samples: 0,
            risk_sum: 0.0,
            risk_max: 0.0,
            label: Label::Unknown,
            channels: 0,
            facts: 0,
            measured: 0,
            points: Vec::new(),
        };
        Self {
            cells: vec![root],
            leaves: vec![0],
            policy,
            observations: 0,
            unplaced: 0,
        }
    }

    #[must_use]
    pub fn policy(&self) -> Policy {
        self.policy
    }

    #[must_use]
    pub fn root(&self) -> &Cell {
        &self.cells[0]
    }

    #[must_use]
    pub fn cell(&self, id: u32) -> Option<&Cell> {
        self.cells.get(id as usize)
    }

    #[must_use]
    pub fn leaf_ids(&self) -> &[u32] {
        &self.leaves
    }

    /// The leaf cell containing a point, creating the partition lazily is not needed: points are
    /// always assigned to whatever leaf exists.
    /// The leaf that contains `x`, or `None` when no leaf does.
    ///
    /// `None` is the honest answer, and the one that used to be silently swallowed: a point that
    /// belongs to no leaf was folded into cell 0, which stopped being a leaf at the first split, so its
    /// measurement left the labels, the coverage and the findings without saying so. [`Atlas::locate`]
    /// still needs a cell for callers that only route, so it keeps the root as its fallback and counts
    /// the event instead.
    #[must_use]
    pub fn leaf_of(&self, x: &[f64]) -> Option<u32> {
        self.leaves
            .iter()
            .copied()
            .find(|id| self.cells[*id as usize].contains(x))
    }

    /// The cell `x` falls in, defaulting to the root when it falls in nothing. Prefer
    /// [`Atlas::leaf_of`], which reports the failure rather than absorbing it; every use of this one
    /// is a place that has to name a cell anyway.
    #[must_use]
    pub fn locate(&self, x: &[f64]) -> u32 {
        self.leaf_of(x).unwrap_or_default()
    }

    /// The cell a measurement is filed under, counting the case where no leaf claims it. Used by the
    /// two places that attach a point to the partition; `locate` is for routing that does not record.
    fn place(&mut self, x: &[f64]) -> u32 {
        let leaf = self.leaf_of(x);
        if leaf.is_none() {
            self.unplaced += 1;
        }
        leaf.unwrap_or_default()
    }

    /// Record one evaluation.
    ///
    /// The observation id is the atlas' own counter, assigned in the order points were handed in — it
    /// is *not* the campaign's record index, because a campaign records probe and swap evaluations it
    /// does not offer the atlas. The ids that end up attached to a labelled cell are the ones
    /// [`Atlas::remeasure`] installs from the finished record set, which is the pass that produces the
    /// report; this counter only orders the online stream the search steers on.
    pub fn record(&mut self, x: &[f64], risk: f64, channels: u8) {
        // For a caller that only knows what spoke: whatever had something to say was, necessarily,
        // applied. The other direction does not hold, which is why a search that wants TRUSTED to be
        // reachable builds the whole point itself.
        self.record_point(Point {
            observation: 0,
            x: x.to_vec(),
            risk,
            channels,
            measured: channels,
            fact: false,
        });
    }

    /// Record one evaluation given in full, and return the observation id it was assigned.
    ///
    /// `observation` is filled in here, in evaluation order, so a caller that constructed the point
    /// with the record id it already holds gets the same number back.
    pub fn record_point(&mut self, mut p: Point) -> u64 {
        let observation = self.observations;
        self.observations += 1;
        p.observation = observation;
        let id = self.place(&p.x) as usize;
        let cell = &mut self.cells[id];
        cell.measured |= p.measured;
        cell.channels |= p.channels;
        cell.facts += u32::from(p.fact);
        cell.samples += 1;
        cell.risk_sum += p.risk;
        cell.risk_max = cell.risk_max.max(p.risk);
        cell.points.push(p);
        observation
    }

    /// Rebuild every cell's measurements from a finished set of evaluations, and label again.
    ///
    /// The partition is kept — it is what the search paid for — but the numbers inside it are the
    /// report's. Without this, a cell is labelled from whatever risk the search could see while it
    /// was looking, and any evidence that only exists after the whole record set is in — a declared
    /// relation tested across probes, an inferred pattern, a precision comparison, a sensitivity
    /// reading whose reference is the experiment's own distribution — can never make a cell
    /// suspicious. The map handed to a reader then disagrees with the evidence printed underneath
    /// it, silently.
    ///
    /// Every evaluation lands in exactly one cell, so this neither invents evidence nor loses it,
    /// and it costs no executions: refinement after this point can only re-arrange measurements
    /// that were already paid for.
    pub fn remeasure(&mut self, points: &[Point]) {
        for cell in &mut self.cells {
            cell.points.clear();
        }
        for p in points {
            let id = self.place(&p.x) as usize;
            self.cells[id].points.push(p.clone());
        }
        for cell in &mut self.cells {
            cell.recompute();
        }
        self.relabel();
    }
}

#[cfg(test)]
mod tests;
