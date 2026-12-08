//! A measurement and the box it lands in.

use super::Label;

/// One measurement inside a cell: the record it came from, where it was, what it was worth and
/// which channels spoke. Keeping the point itself is what lets a split put each measurement in the
/// right child instead of discarding it.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub observation: u64,
    pub x: Vec<f64>,
    pub risk: f64,
    /// Which channels produced evidence about this evaluation.
    pub channels: u8,
    /// Whether one of those channels stated a fact rather than a measurement: a rule that fired, an
    /// output that left the real numbers. See [`Policy::suspicious_channels`].
    pub fact: bool,
    /// Which channels were *applied* to this evaluation, whether or not they had anything to say.
    ///
    /// The distinction is what makes TRUSTED reachable. A cell that was checked against the model's
    /// own rules and its own local response and produced no evidence has `channels == 0` by
    /// construction, so a policy that demands "at least one channel must have spoken" can only ever
    /// be satisfied by a cell that has a finding in it — which means no clean region of any model can
    /// be called trusted, and measured exactly that: an atlas of a one-dimensional model with one
    /// known boundary reported `trusted 0.0000, unknown 0.5347` at a 1200 budget and produced no band
    /// at all, because a band needs two labelled cells that disagree.
    pub measured: u8,
}

/// An axis-aligned box in parameter space, stored as half-open-ish inclusive bounds per axis.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    /// `[axis][0 = low, 1 = high]`, in the units the parameters were declared in.
    pub bounds: Vec<[f64; 2]>,
    pub id: u32,
    pub depth: u8,
    /// How many executions have landed inside this cell.
    pub samples: u32,
    /// Sum of risk scores. `points` already holds every value, but keeping the sum means the
    /// policy can classify a cell without walking them.
    pub risk_sum: f64,
    /// Highest risk seen in the cell. A mean hides a narrow failure; a maximum does not.
    pub risk_max: f64,
    pub label: Label,
    /// Which channels have spoken inside this cell. A cell that only ever heard one channel is
    /// reported as less well understood than one that heard four.
    pub channels: u8,
    /// How many evaluations inside this cell carried an absolute fact. Zero does not mean the cell is
    /// clean; it means whatever is wrong here is wrong by measurement rather than by the model's own
    /// declaration. See [`Policy::suspicious_channels`].
    pub facts: u32,
    /// Which channels have been applied inside this cell. See [`Point::measured`]: this is the mask
    /// an earned TRUSTED is judged against, and `channels` is not.
    pub measured: u8,
    /// Every evaluation that landed here, with the record id, risk and channel mask that came with
    /// it. Kept because the alternative is worse: a split that dropped the parent's measurements
    /// left children with no evidence, so an atlas could become entirely UNKNOWN by refining
    /// itself. With the points present, a split moves each measurement into whichever child now
    /// contains it, labels survive refinement, and a band can only shrink because the evidence
    /// says so.
    pub points: Vec<Point>,
}

impl Cell {
    /// Recompute the aggregates from `points`, after a split moved them between cells.
    pub fn recompute(&mut self) {
        self.samples = self.points.len() as u32;
        self.risk_sum = self.points.iter().map(|p| p.risk).sum();
        self.risk_max = self.points.iter().fold(0.0f64, |a, p| a.max(p.risk));
        self.channels = self.points.iter().fold(0u8, |a, p| a | p.channels);
        self.measured = self.points.iter().fold(0u8, |a, p| a | p.measured);
        self.facts = self.points.iter().filter(|p| p.fact).count() as u32;
        self.label = Label::Unknown;
    }

    /// Every evaluation this cell has seen, oldest first.
    pub fn risks(&self) -> impl Iterator<Item = f64> + '_ {
        self.points.iter().map(|p| p.risk)
    }
}

impl Cell {
    #[must_use]
    pub fn width(&self, axis: usize) -> f64 {
        self.bounds[axis][1] - self.bounds[axis][0]
    }

    #[must_use]
    pub fn center(&self, axis: usize) -> f64 {
        let [lo, hi] = self.bounds[axis];
        lo + (hi - lo) / 2.0
    }

    #[must_use]
    pub fn contains(&self, x: &[f64]) -> bool {
        x.len() == self.bounds.len()
            && self
                .bounds
                .iter()
                .zip(x)
                .all(|([lo, hi], v)| *v >= *lo && *v <= *hi)
    }

    #[must_use]
    pub fn mean_risk(&self) -> f64 {
        if self.samples == 0 {
            0.0
        } else {
            self.risk_sum / self.samples as f64
        }
    }

    /// Volume relative to the root cell, which is how "how much of the space does this cover" is
    /// answered without pretending a 12-dimensional volume is meaningful to a reader.
    #[must_use]
    pub fn relative_size(&self, root: &Cell) -> f64 {
        let mut product = 1.0;
        for axis in 0..self.bounds.len() {
            let total = root.width(axis);
            if total > 0.0 {
                product *= self.width(axis) / total;
            }
        }
        product
    }

    #[must_use]
    pub fn touches(&self, other: &Cell) -> bool {
        self.bounds
            .iter()
            .zip(&other.bounds)
            .all(|([a0, a1], [b0, b1])| {
                // Touching counts: two cells that meet at a face are neighbours, and a boundary between
                // them is real even though they share no volume.
                a1 >= b0 && b1 >= a0
            })
    }
}
