//! What an atlas reports: the bands where a label changes, the coverage of each label, and the CSV.

use super::{Atlas, Label};

impl Atlas {
    /// Intervals along each axis that must contain at least one label transition.
    ///
    /// The band is deliberately *conservative*: it is the union of the two disagreeing cells'
    /// extent along the axis that separates them, because a trusted cell may contain the transition
    /// anywhere inside it and so may its neighbour. That is the honest claim, and it is the claim
    /// that shrinks as refinement proceeds, which is what makes "boundary precision versus
    /// evaluations" a measurement rather than an assertion.
    #[must_use]
    pub fn bands(&self) -> Vec<Band> {
        let mut raw: Vec<Band> = Vec::new();
        for (i, &a) in self.leaves.iter().enumerate() {
            for &b in self.leaves.iter().skip(i + 1) {
                let (ca, cb) = (&self.cells[a as usize], &self.cells[b as usize]);
                if ca.samples == 0 || cb.samples == 0 {
                    continue;
                }
                if ca.label == Label::Unknown || cb.label == Label::Unknown {
                    continue;
                }
                if ca.label.adjacency() == cb.label.adjacency() {
                    // Same class, so no transition is claimed between them: `TRUSTED` beside
                    // `PROVISIONAL` is one quiet neighbourhood reported at two scales, not a boundary.
                    continue;
                }
                for axis in 0..ca.bounds.len() {
                    let [a0, a1] = ca.bounds[axis];
                    let [b0, b1] = cb.bounds[axis];
                    // Separated (or merely touching) on this axis, and overlapping on every other
                    // axis, is what "adjacent across a face" means for boxes.
                    let separated = a1 <= b0 + FACE_EPS || b1 <= a0 + FACE_EPS;
                    if !separated {
                        continue;
                    }
                    if !(0..ca.bounds.len()).all(|other| {
                        other == axis
                            || (ca.bounds[other][1] >= cb.bounds[other][0] - FACE_EPS
                                && cb.bounds[other][1] >= ca.bounds[other][0] - FACE_EPS)
                    }) {
                        continue;
                    }
                    raw.push(Band {
                        axis: axis as u16,
                        lo: a0.min(b0),
                        hi: a1.max(b1),
                        facing: [a1.min(b1), a0.max(b0)],
                        transitions: 1,
                    });
                }
            }
        }
        merge_bands(raw)
    }

    /// A one-line summary that goes into the report: how much of the space has been resolved.
    #[must_use]
    pub fn coverage(&self) -> Coverage {
        let root = self.cells[0].clone();
        let (mut trusted, mut suspicious, mut unknown, mut provisional) = (0.0, 0.0, 0.0, 0.0);
        let mut samples = 0;
        for id in &self.leaves {
            let c = &self.cells[*id as usize];
            samples += c.samples;
            let size = c.relative_size(&root);
            match c.label {
                Label::Trusted => trusted += size,
                Label::Suspicious => suspicious += size,
                Label::Provisional => provisional += size,
                Label::Unknown => unknown += size,
            }
        }
        Coverage {
            trusted,
            suspicious,
            unknown,
            provisional,
            cells: self.leaves.len(),
            samples,
            unplaced: self.unplaced,
        }
    }

    /// How many of the readings the finished partition holds in its leaves are not real numbers.
    ///
    /// This is the quantity [`Trust::NonFiniteBlocksTrust`] acts on, and it is counted rather than
    /// assumed because whether any campaign produces such a reading is a measurement and not a fact of
    /// this code: the risk a point carries comes from `aporia_evidence::fuse`, which clamps its score
    /// into `[0, 1]`, so a search built on fused scores may have none at all. E1.3b's frozen secondary
    /// metric asks for the count per row for exactly that reason — a variant that never fires has to be
    /// reported as a variant that never fired, not as a rule that made the instrument safer.
    ///
    /// Leaves only, because a leaf is what [`Policy::classify`] sees, and because a split leaves its
    /// parent's statistics in place — the parent simply drops out of the leaf list — so walking the
    /// cells as well would count one measurement once per generation that held it.
    #[must_use]
    pub fn non_finite_readings(&self) -> u64 {
        self.leaves
            .iter()
            .filter_map(|id| self.cells.get(*id as usize))
            .map(|c| c.points.iter().filter(|p| !p.risk.is_finite()).count() as u64)
            .sum()
    }

    /// Write the atlas as CSV, the machine-readable form a reviewer can open in anything.
    #[must_use]
    pub fn to_csv(&self) -> String {
        use std::fmt::Write as _;
        let root = self.cells[0].clone();
        let mut out = String::new();
        let _ = write!(
            out,
            "cell,depth,label,samples,mean_risk,max_risk,channels,facts,measured,relative_size"
        );
        for i in 0..root.bounds.len() {
            let _ = write!(out, ",lo{i},hi{i}");
        }
        out.push('\n');
        for id in &self.leaves {
            let c = &self.cells[*id as usize];
            let _ = write!(
                out,
                "{},{},{},{},{:.6},{:.6},{},{},{},{:.6}",
                c.id,
                c.depth,
                c.label.name(),
                c.samples,
                c.mean_risk(),
                c.risk_max,
                c.channels,
                c.facts,
                c.measured,
                c.relative_size(&root)
            );
            for axis in 0..c.bounds.len() {
                let _ = write!(out, ",{},{}", c.bounds[axis][0], c.bounds[axis][1]);
            }
            out.push('\n');
        }
        out
    }
}

/// Tolerance for treating two box faces as touching. Cells meet at a shared coordinate, and
/// bisecting in floating point does not always reproduce it bit for bit.
pub const FACE_EPS: f64 = 1e-12;

/// The interval along one axis across which at least one label change was observed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub axis: u16,
    /// The conservative interval that must contain the transition.
    pub lo: f64,
    pub hi: f64,
    /// The facing edges of the two cells: `[upper edge of the lower cell, lower edge of the upper
    /// cell]`, which for a well-refined atlas is where the transition actually is.
    pub facing: [f64; 2],
    pub transitions: u32,
}

impl Band {
    #[must_use]
    pub fn width(&self) -> f64 {
        self.hi - self.lo
    }

    /// Does this band contain the true transition? Only meaningful against a benchmark with a known
    /// answer, which is why the corpus carries one.
    #[must_use]
    pub fn contains(&self, value: f64) -> bool {
        self.lo - FACE_EPS <= value && value <= self.hi + FACE_EPS
    }
}

/// Merge overlapping bands on the same axis, keeping the number of distinct transitions seen.
///
/// Without this, twenty cells straddling one transition produce twenty bands and a reader cannot
/// tell a wide boundary from many neighbouring ones.
#[must_use]
fn merge_bands(mut raw: Vec<Band>) -> Vec<Band> {
    let mut out: Vec<Band> = Vec::new();
    raw.sort_by(|a, b| {
        a.axis
            .cmp(&b.axis)
            .then(a.lo.partial_cmp(&b.lo).unwrap_or(std::cmp::Ordering::Equal))
    });
    for band in raw {
        match out.last_mut() {
            Some(prev) if prev.axis == band.axis && band.lo <= prev.hi => {
                prev.hi = prev.hi.max(band.hi);
                prev.facing = [
                    prev.facing[0].min(band.facing[0]),
                    prev.facing[1].max(band.facing[1]),
                ];
                prev.transitions += 1;
            }
            _ => out.push(band),
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coverage {
    pub trusted: f64,
    pub suspicious: f64,
    pub unknown: f64,
    /// Volume the atlas calls quiet and refuses to certify because it is coarser than
    /// [`Policy::certify_share`]. Kept out of both `trusted` and `unknown` on purpose: adding it to
    /// `unknown` would let a policy turn a claim into an uncertainty statistic by renaming it, and
    /// adding it to `trusted` would be the fault this state exists to stop. Under
    /// [`Resolution::Current`] it is always zero, which is what makes the committed measurements'
    /// coverage line up with the numbers published from them.
    pub provisional: f64,
    pub cells: usize,
    pub samples: u32,
    /// Measurements the partition could not place. See [`Atlas::leaf_of`].
    pub unplaced: u32,
}

impl Coverage {
    /// Fraction of the space that carries a definite label. `unknown` is what is left.
    #[must_use]
    pub fn resolved(&self) -> f64 {
        (self.trusted + self.suspicious).clamp(0.0, 1.0)
    }

    /// The figure a *search* credits itself with: everything that is not "we could not measure",
    /// including [`Label::Provisional`].
    ///
    /// Distinct from [`Coverage::resolved`] for one reason, and it is a load-bearing one.
    /// `PROVISIONAL` is `TRUSTED` with the claim withheld, so a progress signal built on `resolved()`
    /// would shrink the moment certification is withheld -- and the acquisition that spends the next
    /// evaluations on a shrinking signal places different points, which builds a different partition.
    /// The control arm and the withholding arm would then be two searches rather than one search making
    /// two claims, and the difference between their numbers would measure point placement instead of
    /// semantics. Measured on the E1.4 pilot before this existed: the two arms disagreed on cell counts
    /// on three of five entries (98 against 93, 303 against 253, 378 against 411) purely because the
    /// label reached the credit.
    #[must_use]
    pub fn credit(&self) -> f64 {
        (self.trusted + self.suspicious + self.provisional).clamp(0.0, 1.0)
    }
}
