//! Labelling and refinement: how an atlas turns measurements into labels and splits cells that
//! straddle a boundary.

use super::{Atlas, Cell, Label, Point, Policy};
use aporia_ir::Model;

impl Atlas {
    /// Re-classify every leaf. Kept separate from `record` so a run can record a batch and then
    /// label once, which is cheaper and makes the label of a cell reproducible from its statistics.
    pub fn relabel(&mut self) {
        for id in self.leaves.clone() {
            let (policy, cell) = (self.policy, &mut self.cells[id as usize]);
            cell.label = policy.classify(cell);
        }
    }

    /// Split every leaf that looks like it straddles a transition: it has seen enough to have an
    /// opinion, it is not already at the depth limit, and either it is suspicious, or its mean risk
    /// says something is inside it, or it sits next to a cell with a different label — or, under a
    /// [`Resolution`] that demands it, it is quiet and coarser than [`Policy::certify_share`].
    ///
    /// That fourth reason is the whole of [`Resolution::Demand`], and it is the only way this partition
    /// ever looks at a quiet cell at all: nothing above fires on a leaf that has been sampled, is
    /// unflagged and has a neighbour with the same claim, so under the committed rule a coarse quiet
    /// leaf is certified at its own scale forever and no label can tell a reader that the scale was
    /// never tested. The reason is restricted to [`Policy::quiet`] cells rather than opened to any
    /// coarse leaf for the reason the paragraph below records: a leaf that is already `UNKNOWN` from
    /// too few samples gets *less* evidence from a split, never more.
    ///
    /// What it costs is measured, not assumed. A split shares the parent's samples out, so demanding
    /// resolution deep enough buys cells that fail [`Policy::min_samples`] and land in `UNKNOWN` — a
    /// fall in certified volume that is a withdrawal of claim rather than a discovery, which is why
    /// E1.4 reports UNKNOWN area and localisation beside the certified volume, and why its decision
    /// rule refuses an arm that stops certifying as anything other than safe.
    ///
    /// The sample requirement applies to *every* reason for splitting, including suspicion. It used
    /// to apply only to the mean-risk branch, and measured what that cost: at a 640 budget the atlas
    /// of a one-dimensional model grew to 881 leaves holding one evaluation each, because every point
    /// that carried absolute evidence — one NaN is a fact, and a fact does not need four samples to be
    /// a fact — drilled to `max_depth` on its own, and no cell ever accumulated the samples a
    /// `TRUSTED` needs. Nothing was trusted, so no two labelled cells disagreed, so no band was
    /// reported, on a model whose boundary is a single known square root. Resolution that follows
    /// evidence cannot be paid for by empty cells: a split has to be worth two measurements before it
    /// is worth making.
    ///
    /// Returns the number of cells created, which is the quantity the search's cost model cares
    /// about.
    pub fn refine(&mut self) -> usize {
        let before = self.cells.len();
        let leaves = self.leaves.clone();
        let mut keep = Vec::with_capacity(leaves.len());
        let mut added = Vec::new();
        for id in leaves {
            let should_split = {
                let cell = &self.cells[id as usize];
                let worth_splitting = cell.samples >= self.policy.min_samples
                    && (cell.label == Label::Suspicious
                        || cell.mean_risk() > self.policy.refine_below
                        || (self.policy.resolution.demands()
                            && self.policy.quiet(cell)
                            && self.policy.unsupported(cell))
                        || self.has_disagreeing_neighbour(id));
                cell.depth < self.policy.max_depth && worth_splitting
            };
            if !should_split {
                keep.push(id);
                continue;
            }
            let children = self.split(id);
            match children {
                Some(ids) => added.extend(ids),
                None => keep.push(id),
            }
        }
        self.leaves
            .retain(|id| keep.contains(id) || added.contains(id));
        // A parent that was split is no longer a leaf, so keep only the survivors and the new ones.
        // The split parents drop out and their children take their place.
        self.leaves = keep.into_iter().chain(added).collect();
        self.relabel();
        self.cells.len() - before
    }

    /// Bisect one cell along the axis with the largest normalised extent, so depth is spent where
    /// the box is fuzziest rather than cycling through axes that are already narrow.
    ///
    /// The parent's measurements are distributed to whichever child now contains them. A point
    /// lands in exactly one child, so refinement can neither invent evidence nor lose it, and a
    /// cell's label always traces back to evaluations that really ran inside it.
    pub(super) fn split(&mut self, id: u32) -> Option<Vec<u32>> {
        let parent = self.cells.get(id as usize)?.clone();
        let root = self.cells[0].clone();
        let axis = (0..parent.bounds.len()).max_by(|&a, &b| {
            let ra = parent.width(a) / root.width(a).max(1e-30);
            let rb = parent.width(b) / root.width(b).max(1e-30);
            ra.partial_cmp(&rb).unwrap_or(std::cmp::Ordering::Equal)
        })?;
        let mid = parent.center(axis);
        if !(mid.is_finite() && mid > parent.bounds[axis][0] && mid < parent.bounds[axis][1]) {
            return None;
        }
        let base = self.cells.len() as u32;
        let halves: Vec<[f64; 2]> =
            vec![[parent.bounds[axis][0], mid], [mid, parent.bounds[axis][1]]];
        let mut children = Vec::with_capacity(2);
        for (side, bound) in halves.into_iter().enumerate() {
            let mut bounds = parent.bounds.clone();
            bounds[axis] = bound;
            let mut points: Vec<Point> = parent
                .points
                .iter()
                .filter(|p| {
                    let v = p.x.get(axis).copied().unwrap_or(f64::NAN);
                    if side == 0 {
                        v <= bound[1]
                    } else {
                        v > bound[0]
                    }
                })
                .cloned()
                .collect();
            points.sort_by_key(|p| p.observation);
            children.push(Cell {
                bounds,
                id: base + side as u32,
                depth: parent.depth + 1,
                samples: 0,
                risk_sum: 0.0,
                risk_max: 0.0,
                label: Label::Unknown,
                channels: 0,
                facts: 0,
                measured: 0,
                points,
            });
        }
        for child in &mut children {
            child.recompute();
        }
        let ids: Vec<u32> = children.iter().map(|c| c.id).collect();
        // The parent keeps its statistics but stops being a leaf, so it is never double-counted in
        // coverage; `refine` removes it from the leaf list.
        self.cells.extend(children);
        Some(ids)
    }

    /// Every box this model's partition rule is *permitted* to build, from the root down to
    /// [`Policy::max_depth`], produced by [`Atlas::split`] and by nothing else.
    ///
    /// This is the geometry behind a reachability question, and it is stated here rather than in the
    /// crate that asks the question because the answer is only as good as its agreement with the
    /// partition a run actually builds: a second implementation of "what boxes could this atlas have"
    /// is a second implementation that can drift, and the drift would show up as an experiment
    /// declaring a region resolvable that the atlas can never reach.
    ///
    /// It is the whole tree and not only its deepest level, because the quantity a caller wants is the
    /// best overlap any permitted leaf could hold. Every cell that ever exists in a real run is a node
    /// of this tree — refinement only ever splits cells, and the axis it picks depends on the cell's
    /// bounds and the root's, not on what evidence happened to arrive — so no run can produce a box
    /// that is missing here. The *order* in which `refine` reaches them depends on evidence; the set
    /// does not, which is what makes this computable before a run instead of after it.
    ///
    /// `None` when the tree would hold more cells than [`Atlas::PARTITION_CELL_CAP`]. A depth cap is a
    /// promise that the partition is finite, and an enumerator that walks it must not be the thing that
    /// runs out.
    #[must_use]
    pub fn permitted_partition(model: &Model, policy: Policy) -> Option<Vec<Cell>> {
        let mut atlas = Atlas::new(model, policy);
        let mut out: Vec<Cell> = vec![atlas.cells[0].clone()];
        let mut frontier: Vec<u32> = vec![0];
        while !frontier.is_empty() {
            let mut next = Vec::new();
            for id in frontier {
                if atlas.cells[id as usize].depth >= policy.max_depth {
                    continue;
                }
                // `split` is the atlas's own rule: the longest normalised axis, halved, and `None` when
                // the midpoint is not strictly inside the cell. A cell that cannot be split — a
                // zero-width axis, a domain that is a single point — ends its branch here exactly as it
                // would in a run.
                let Some(children) = atlas.split(id) else {
                    continue;
                };
                for child in children {
                    if out.len() >= Self::PARTITION_CELL_CAP {
                        return None;
                    }
                    out.push(atlas.cells[child as usize].clone());
                    next.push(child);
                }
            }
            frontier = next;
        }
        Some(out)
    }

    /// How many boxes [`Atlas::permitted_partition`] will enumerate before refusing. A full binary
    /// tree to depth `d` holds `2^(d+1) - 1` cells, so this cap admits a depth of fifteen — three past
    /// the frozen policy's twelve, whose tree is 8,191 cells, and far past any depth an atlas is asked
    /// to reach in this repository.
    pub const PARTITION_CELL_CAP: usize = 1 << 16;

    fn has_disagreeing_neighbour(&self, id: u32) -> bool {
        let me = &self.cells[id as usize];
        if me.label == Label::Unknown || me.samples == 0 {
            return false;
        }
        self.leaves
            .iter()
            .filter(|other| **other != id)
            .any(|other| {
                let o = &self.cells[*other as usize];
                // Compared by [`Label::adjacency`] and not by equality, so that adding
                // `PROVISIONAL` cannot move a partition: an arm that withholds certification has to be
                // the same atlas as the arm that does not, or the difference between their numbers
                // would be a difference in where the search went and not in what the leaf claims.
                o.samples > 0
                    && o.label != Label::Unknown
                    && o.label.adjacency() != me.label.adjacency()
                    && me.touches(o)
            })
    }
}
