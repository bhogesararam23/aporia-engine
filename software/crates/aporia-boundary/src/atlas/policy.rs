//! The thresholds that decide a label.

use super::{Cell, Certify, Label, Resolution, Trust};

/// The thresholds that decide a label, and nothing else. Held apart from the partition so an
/// experiment can record exactly what it meant by "suspicious".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Policy {
    /// Mean risk at or above which a cell is suspicious.
    pub suspicious_mean: f64,
    /// Peak risk at or above which a cell is suspicious, whatever its mean, because a narrow failure
    /// inside a large cell is still a failure.
    pub suspicious_peak: f64,
    /// Below this many samples a cell cannot be called trusted, only unknown.
    pub min_samples: u32,
    /// How many distinct channels must have been *applied* inside a cell for a "trusted" to be
    /// earned: one sensor looking at a point and finding nothing is a thinner claim than four looking
    /// at it and finding nothing.
    ///
    /// Judged against [`Cell::measured`], not [`Cell::channels`]. The mask of channels that *spoke* is
    /// empty exactly where a cell is clean, so requiring a channel to have spoken would make TRUSTED
    /// unreachable — which is what it was, and what made every atlas report nothing but UNKNOWN and
    /// SUSPICIOUS and therefore no bands at all.
    pub min_channels: u32,
    /// Depth at which a cell stops being split, so the atlas cannot grow without bound.
    pub max_depth: u8,
    /// Mean risk below which a cell is worth splitting again looking for the transition.
    pub refine_below: f64,
    /// How many channels must have spoken about the *same evaluation* for that evaluation to make a
    /// cell suspicious on measurement alone.
    ///
    /// One channel's opinion, however loud, is a lead: it says this quantity behaves unusually here,
    /// which a correct model does all the time. A square-root domain has an infinite slope at the
    /// edge of its own legal region; a symplectic integrator over a long horizon genuinely swings
    /// 700x harder in one part of its step-size range than in another. Those are true statements
    /// about the region and not defects in the model, and after every measurement fix in `0014` and
    /// `0015` they are what remained: no control sweep in the ladder was clean at every budget, and
    /// the flags left were single-channel sensitivity.
    ///
    /// An evaluation carrying an absolute item — a rule that fired, an output that left the real
    /// numbers — clears the bar on its own, because that is not an opinion about the model's
    /// behaviour but a fact against the model's own declaration.
    pub suspicious_channels: u32,
    /// Which extra truth-blind requirement [`Policy::classify`] applies before it hands out `Trusted`.
    ///
    /// [`Trust::Current`] is the semantics every committed measurement in this repository was made
    /// under, and it is not decoration around the numbers above: the variant is part of what a run
    /// means, so it travels into the recorded configuration, into the experiment plan and its
    /// measurement identity whenever it is not `Current`, and into the archive directory name. See
    /// [`Trust`].
    pub trust: Trust,
    /// The scale below which this instrument will not certify a leaf, as a fraction of the root cell's
    /// volume. Read only when [`Policy::resolution`] is not [`Resolution::Current`], and inert at that
    /// point rather than decorative: it is the single number the two resolution rules act on, so an arm
    /// that demands more resolution and an arm that withholds certification can be compared at all.
    ///
    /// Expressed as a fraction rather than a depth because a depth would be a statement about this
    /// partition rule's bisection and a fraction is a statement about the space. The value the
    /// experiments freeze is 2^-8: four bisections above the finest leaf the default depth cap permits.
    pub certify_share: f64,
    /// Which requirement, if any, this policy places on a leaf's *scale* before it certifies it, and
    /// what it does when the scale is not there. See [`Resolution`].
    pub resolution: Resolution,
    /// What a leaf's adequacy is measured against when [`Policy::resolution`] is not
    /// [`Resolution::Current`]: its geometric scale or its evidence density. See [`Certify`].
    ///
    /// [`Certify::Size`] reproduces the committed predicate exactly, so this field is inert at its
    /// default and a run that does not name it is the run every published row came from.
    pub certify: Certify,
    /// The evaluations per domain-volume a leaf must hold before this policy will certify it, read only
    /// under [`Certify::Density`].
    ///
    /// Its default is not a second tuned constant: it is what the size bar and the sample floor jointly
    /// imply, [`Policy::min_samples`] evaluations inside a leaf of [`Policy::certify_share`] of the
    /// domain — `4 / 2⁻⁸ = 1024`. The two rules therefore disagree only where the arithmetic says they
    /// must, on a leaf that is coarse and densely measured or fine and thinly measured, and a
    /// difference between an arm under one and an arm under the other is a difference about which of
    /// the two quantities certification was resting on.
    pub certify_density: f64,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            suspicious_mean: 0.45,
            suspicious_peak: 0.7,
            min_samples: 4,
            min_channels: 1,
            max_depth: 12,
            refine_below: 0.12,
            suspicious_channels: 2,
            trust: Trust::Current,
            // 2^-8, four bisections above the finest leaf `max_depth` above permits. Inert under the
            // `resolution` default, and stated rather than left at zero so that a policy built by
            // hand and switched on measures something a reader can name.
            certify_share: 0.003_906_25,
            resolution: Resolution::Current,
            certify: Certify::Size,
            // min_samples over certify_share: four evaluations inside a leaf of 2⁻⁸ of the domain is
            // one per 2⁻¹⁰ of it. Derived from the two constants above rather than chosen beside them,
            // so the two criteria start at the same operating point.
            certify_density: 1_024.0,
        }
    }
}

impl Policy {
    /// How many distinct channels must have been applied inside a leaf for this policy to trust it:
    /// the policy's own floor, or the trust variant's, whichever is *stricter*.
    ///
    /// Deliberately a maximum rather than an override. Two places could otherwise state the bar — the
    /// field and the variant — and a caller that set `min_channels: 1` under `Trust::MinChannelsTwo`
    /// would be measured under whichever number the code happened to read last. Under
    /// [`Trust::Current`] the floor is zero and this returns [`Policy::min_channels`] exactly, which is
    /// what keeps the committed measurements' bar where it was.
    #[must_use]
    pub fn min_channels_required(&self) -> u32 {
        self.min_channels.max(self.trust.min_channels_floor())
    }

    /// Whether a leaf holding a reading that is not a real number may be trusted under this policy.
    #[must_use]
    pub fn blocks_non_finite(&self) -> bool {
        self.trust.blocks_non_finite()
    }

    /// Whether a leaf is coarser than the scale this policy certifies at.
    ///
    /// A split bisects one axis of one cell, so a leaf at depth `d` holds exactly 2^-`d` of its root's
    /// volume whichever axis was chosen — which is what lets this predicate read the depth the cell
    /// already carries instead of reconstructing a volume from the root, and what makes it agree with
    /// [`Cell::relative_size`]. A test pins that agreement, because the metric reports volume and this
    /// hands out labels, and the two have to mean the same cell by "too coarse".
    ///
    /// Deliberately independent of [`Policy::resolution`]: whether a cell was certified at a scale the
    /// experiment calls too coarse has to be answerable of an arm that never asked the question, or the
    /// control cannot be scored on the yardstick the variants are scored on.
    #[must_use]
    pub fn coarse(&self, cell: &Cell) -> bool {
        0.5f64.powi(i32::from(cell.depth)) > self.certify_share
    }

    /// Whether the leaf holds fewer evaluations per domain-volume than [`Policy::certify_density`]
    /// demands — the density predicate on its own, so a report can state what a density rule would
    /// have withheld from an arm that was not running one.
    ///
    /// `2^-depth` is the leaf's volume for this arithmetic by the same argument [`Policy::coarse`]
    /// gives, and the quotient is finite because a depth is a bounded integer and a leaf of depth 0 has
    /// the volume of its own root.
    #[must_use]
    pub fn thinly_measured(&self, cell: &Cell) -> bool {
        let volume = 0.5f64.powi(i32::from(cell.depth));
        f64::from(cell.samples) / volume < self.certify_density
    }

    /// Whether this policy will certify the leaf at all, under whichever criterion [`Policy::certify`]
    /// names. `true` means it will not: the leaf is short of the scale the policy claims at, or short
    /// of the evidence its claim would need.
    ///
    /// Under [`Certify::Size`] this is exactly [`Policy::coarse`], which is what makes the density axis
    /// an addition rather than a revision: every committed label, every `coarse_certified_volume` and
    /// every reproduction of a published row goes through this function and gets the answer it got
    /// before.
    ///
    /// A leaf with no samples is uncertifiable under the density rule by construction — zero
    /// evaluations of any volume is zero — and cannot be under the size rule, because [`Policy::classify`]
    /// sends an under-sampled leaf to `UNKNOWN` long before a scale question is asked.
    #[must_use]
    pub fn unsupported(&self, cell: &Cell) -> bool {
        match self.certify {
            Certify::Size => self.coarse(cell),
            Certify::Density => self.thinly_measured(cell),
        }
    }

    /// Whether a leaf's label is a claim of quietness rather than of trouble or of no evidence: the
    /// class that certification is granted in, and the class a resolution rule is allowed to act on.
    /// [`Label::Provisional`] is in it because it is quiet, and out of it as a *claim* because
    /// withholding is what puts it there.
    #[must_use]
    pub fn quiet(&self, cell: &Cell) -> bool {
        cell.label.adjacency() == Label::Trusted.adjacency()
    }

    /// Classify one cell from its accumulated statistics.
    #[must_use]
    pub fn classify(&self, cell: &Cell) -> Label {
        // A reading that is not a number is not a clean bill either. Every comparison below is false
        // against NaN, so a poisoned cell used to fall through the bottom of this function labelled
        // `Trusted` — the one outcome this instrument must never hand out for want of information.
        // `fuse` keeps scores finite, so this guards a caller that did not.
        //
        // Only NaN is refused here. An infinite risk is an extreme *value*, which the ordinary
        // comparison reads as flagged, and calling it unmeasurable would be the opposite mistake.
        if cell.mean_risk().is_nan() || cell.risk_max.is_nan() {
            return Label::Unknown;
        }
        let flagged =
            cell.risk_max >= self.suspicious_peak || cell.mean_risk() >= self.suspicious_mean;
        if flagged {
            // The cell looks troubled in aggregate; say so only for an evaluation that either holds
            // a fact or was seen the same way by two independent channels.
            if cell.points.iter().any(|p| {
                p.risk >= self.suspicious_mean
                    && (p.fact || p.channels.count_ones() >= self.suspicious_channels)
            }) {
                return Label::Suspicious;
            }
            return Label::Unknown;
        }
        if cell.samples < self.min_samples {
            return Label::Unknown;
        }
        if self.blocks_non_finite() && cell.points.iter().any(|p| !p.risk.is_finite()) {
            // Reachable as a code path only under a variant: the branch above already catches a NaN
            // aggregate and everything at or above the peak bar, so what is left here is a leaf whose
            // *individual* reading left the real numbers without moving either aggregate. A `-inf`
            // risk is that case — [`Cell::recompute`] folds the maximum from `0.0`, so it does not
            // lower `risk_max`, and a mean below the bar keeps the cell unflagged.
            //
            // Whether any campaign ever produces such a reading is a measurement and not a fact of this
            // function: `aporia_evidence::fuse` clamps its score into `[0, 1]`, so a search built on
            // fused scores has no non-real risk to record. E1.3b counts non-finite readings per row for
            // exactly that reason — a variant that never fires is reported as never firing, not as a
            // rule that made the instrument safer.
            return Label::Unknown;
        }
        if cell.measured.count_ones() < self.min_channels_required() {
            return Label::Unknown;
        }
        if self.resolution.withholds() && self.unsupported(cell) {
            // Everything above says this leaf is sampled, measured and quiet, and this line asks the one
            // question [`Trust`] never asks: was it measured at the scale this policy claims at, which
            // [`Policy::certify`] decides between a leaf's size and its sample density. Reaching it is a
            // fact about the cell rather than about any declared region, so unlike the two committed
            // rules this one fires wherever the partition is short of the bar — which is why it is priced
            // on a clean entry as well as on a violated one, and why a reader gets to see the price.
            //
            // It says nothing about whether a violation is inside. The instrument is still truth-blind
            // here, and the claim withheld is certification, not knowledge: `PROVISIONAL` is the atlas
            // reporting that it did not look closely enough to promise anything, which is a smaller
            // claim than `TRUSTED` and a larger one than `UNKNOWN`.
            return Label::Provisional;
        }
        Label::Trusted
    }
}
