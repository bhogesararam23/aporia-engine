//! What the atlas says about a cell, and how much of that a reader may rely on.

use super::Policy;

/// What the atlas says about a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Label {
    /// Not enough evidence to classify. The default, and the honest answer more often than a reader
    /// will expect.
    Unknown,
    /// Sampled, nothing unusual seen. Never "proven correct".
    Trusted,
    /// Sampled and quiet, and coarser than the resolution this instrument certifies at.
    ///
    /// The state exists because [`Label::Trusted`] was being handed out at whatever scale the search
    /// happened to reach: [`Atlas::refine`] cuts a leaf that is suspicious, that carries risk, or that
    /// has a disagreeing neighbour, and never merely because it is coarse — so a leaf that no
    /// evaluation had troubled was certified as though it had been examined. `PROVISIONAL` says
    /// something narrower than `TRUSTED` and something more than `UNKNOWN`: nothing was found at this
    /// scale, and this scale is not the one a claim is made at.
    ///
    /// It is not a softer `UNKNOWN`, and the difference is a measurement rather than a definition.
    /// `UNKNOWN` is reached by a leaf with too few samples, no applied channel, or a reading that is
    /// not a number; those do not become certifiable by bisecting the cell. A `PROVISIONAL` leaf holds
    /// the samples and the channels already, so refinement can turn it into either of the definite
    /// labels without buying evidence — which is why E1.4 pairs this state with an arm that demands the
    /// refinement and measures whether the two states separate.
    ///
    /// Reached only under a [`Resolution`] that withholds certification. Under
    /// [`Resolution::Current`], which every committed measurement in this repository used, no leaf is
    /// ever labelled `PROVISIONAL`.
    Provisional,
    /// Evidence points at a problem somewhere in here.
    Suspicious,
}

impl Label {
    #[must_use]
    pub fn code(self) -> char {
        match self {
            Self::Unknown => '?',
            Self::Trusted => 'T',
            Self::Provisional => 'P',
            Self::Suspicious => 'S',
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Unknown => "UNKNOWN",
            Self::Trusted => "TRUSTED",
            Self::Provisional => "PROVISIONAL",
            Self::Suspicious => "SUSPICIOUS",
        }
    }

    /// Which cells count as disagreeing for the purposes of refinement and boundary bands.
    ///
    /// `PROVISIONAL` shares a class with `TRUSTED` deliberately, and it is the reason this method
    /// exists instead of a bare `!=` on the label: an arm that withholds certification must not also
    /// move the partition, or the difference between it and the control would be a difference in where
    /// the search went rather than in what the atlas claims. With this class, a partition built under
    /// [`Resolution::Current`] and one built under [`Resolution::Withhold`] are the same partition,
    /// cell for cell, and the only thing that differs is the word on it.
    #[must_use]
    pub fn adjacency(self) -> u8 {
        match self {
            Self::Unknown => 0,
            Self::Suspicious => 1,
            Self::Trusted | Self::Provisional => 2,
        }
    }
}

/// Which truth-blind extra requirement a quiet leaf must satisfy before it may be called `Trusted`.
///
/// A named variant rather than a knob, and the reason is the one E1.3 left behind. `min_channels` and
/// a non-finite rule are both reachable already from a caller that builds a [`Policy`] by hand, so
/// what a measurement means cannot be "whatever numbers the caller happened to set": it has to be the
/// rule the report names. `Current` is not a neutral default sitting beside three interesting
/// options — it *is* the semantics that produced every committed number in this repository, and an
/// experiment that names it is obliged to produce those numbers again unchanged. The other three are
/// the two live mechanisms 0038's post-mortem found, plus their conjunction: a leaf certified on one
/// sensor's silence, a leaf certified although it holds a reading that is not a real number, and both
/// at once — because two rules that each remove some over-claim are not one rule that removes it
/// twice, and that has to be measured rather than assumed.
///
/// None of them reads a declared region. That is a requirement and not a style preference: a trust
/// rule that consulted truth would make the instrument mark its own homework, which is what 0037's
/// correction C8 was written to keep out of the corpus. Every variant here is a function of
/// statistics the atlas already holds for its own reasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trust {
    /// Today's rule and every committed measurement's: `min_samples` evaluations, at least
    /// [`Policy::min_channels`] channels applied, nothing flagged. Adding a variant must leave the
    /// numbers this one produces exactly where they are.
    Current,
    /// At least two distinct channels must have been applied inside the leaf before it may be
    /// trusted, whatever the policy's own floor says. One sensor looking at a quiet region and
    /// finding nothing is a thinner claim than two doing it.
    MinChannelsTwo,
    /// A leaf holding a reading that is not a real number may be suspicious and may be unknown, but
    /// it may not be trusted.
    ///
    /// This is wider than it sounds. `classify` already refuses NaN, because every comparison against
    /// NaN is false and a poisoned cell used to fall out of the bottom of that function labelled
    /// `Trusted`. What it does *not* do is look at the readings: an aggregate can hide one.
    /// [`Cell::recompute`] folds `risk_max` starting at `0.0`, so a leaf whose only unusual reading is
    /// `-inf` keeps a finite maximum and a mean below the flag bar, and under [`Trust::Current`] a
    /// leaf like that is a trusted one.
    NonFiniteBlocksTrust,
    /// Both of the above, because their interaction is exactly the kind of thing an experiment runs to
    /// find out.
    BothRules,
}

impl Trust {
    /// Every variant, in the order a report lists them, [`Trust::Current`] first because it is the one
    /// every other is measured against.
    pub const ALL: [Trust; 4] = [
        Trust::Current,
        Trust::MinChannelsTwo,
        Trust::NonFiniteBlocksTrust,
        Trust::BothRules,
    ];

    /// The names a plan, a protocol file and an archive use for a variant. One name each, in both
    /// directions — the discipline that killed the `halton` alias in `aporia_search::Strategy`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::MinChannelsTwo => "min-channels-2",
            Self::NonFiniteBlocksTrust => "non-finite-blocks-trust",
            Self::BothRules => "both-trust-rules",
        }
    }

    /// Exactly the names [`Trust::name`] produces, so a refusal can never list a vocabulary the parser
    /// has stopped accepting.
    #[must_use]
    pub fn names() -> [&'static str; 4] {
        [
            Self::Current.name(),
            Self::MinChannelsTwo.name(),
            Self::NonFiniteBlocksTrust.name(),
            Self::BothRules.name(),
        ]
    }

    /// Parse a variant name. An unknown name is `None` and every caller of this refuses it: a trust
    /// rule that fell back to a default would silently re-measure a published experiment.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "current" => Self::Current,
            "min-channels-2" => Self::MinChannelsTwo,
            "non-finite-blocks-trust" => Self::NonFiniteBlocksTrust,
            "both-trust-rules" => Self::BothRules,
            _ => return None,
        })
    }

    /// The channel floor this variant demands on top of the policy's own, or zero when it demands
    /// none. Zero rather than one so that [`Policy::min_channels_required`] is the *stricter* of the
    /// two numbers and never a third opinion.
    #[must_use]
    pub fn min_channels_floor(self) -> u32 {
        match self {
            Self::Current | Self::NonFiniteBlocksTrust => 0,
            Self::MinChannelsTwo | Self::BothRules => 2,
        }
    }

    /// Whether a non-real reading inside a leaf blocks `Trusted` under this variant.
    #[must_use]
    pub fn blocks_non_finite(self) -> bool {
        matches!(self, Self::NonFiniteBlocksTrust | Self::BothRules)
    }

    /// The policy a variant names, over the default thresholds. This is the one place a name becomes a
    /// [`Policy`]; a plan that carries a variant uses it here rather than keeping a second copy of the
    /// numbers.
    #[must_use]
    pub fn policy(self) -> Policy {
        Policy {
            trust: self,
            ..Policy::default()
        }
    }
}

/// What the instrument requires of a cell's *scale* before it certifies it, and what it does when the
/// scale is not there.
///
/// The other axis on [`Policy`] moves what a trusted leaf must have *in* it — evaluations, applied
/// channels, real numbers — and [`Trust`] records the measured result of tightening those: on a corpus
/// chosen to be resolvable, no truth-blind requirement reduced certified-over-true volume, and the one
/// arm that reached zero did it by trusting nothing at all. This axis is about the geometry of the leaf
/// rather than its evidence, and it asks whether a leaf that is quiet because nothing was ever looked
/// for inside it is a different claim from a leaf that is quiet because looking did not find anything.
///
/// Two things can be demanded, independently, which is why this is a four-variant grid rather than a
/// list of rules:
///
/// * *demanding resolution* changes the partition — [`Atlas::refine`] bisects a quiet cell that is
///   coarser than [`Policy::certify_share`] even though nothing about its evidence says to;
/// * *withholding certification* changes only what the partition claims — a quiet coarse cell becomes
///   [`Label::Provisional`] and is counted as neither certified nor unmeasurable.
///
/// `Withhold` alone leaves the cells where they are, by [`Label::adjacency`], so it can be compared
/// with `Current` as a difference in claims and nothing else. `Demand` alone leaves the labels where
/// they are, so a fall in certified volume there is a fall caused by the partition actually going
/// finer — and, since a split shares the parent's samples out, by some children then failing
/// [`Policy::min_samples`] and becoming `UNKNOWN`. Whether that trade is worth anything is what E1.4
/// measures; nothing in this type pretends it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// The semantics every committed measurement in this repository was made under: a leaf that is
    /// sampled, measured and unflagged is trusted whatever its size. A new variant must leave the
    /// labels and the partition this one produces exactly where they are.
    Current,
    /// Bisect a quiet leaf while it is coarser than [`Policy::certify_share`], subject to the same
    /// sample floor and depth cap the committed rule already obeys.
    Demand,
    /// Do not certify a quiet leaf that is coarser than [`Policy::certify_share`]: label it
    /// [`Label::Provisional`] instead.
    Withhold,
    /// Both, because the combination is the one a reader will actually want — look closer, and hold
    /// back the claim on whatever still cannot be resolved — and because it is the only arm that can
    /// show whether the two axes are independent or interfere.
    DemandAndWithhold,
}

impl Resolution {
    /// Every variant, in the order a report lists them, [`Resolution::Current`] first because it is the
    /// one every other is measured against.
    pub const ALL: [Resolution; 4] = [
        Resolution::Current,
        Resolution::Demand,
        Resolution::Withhold,
        Resolution::DemandAndWithhold,
    ];

    /// The names a plan, a protocol file and an archive use for a variant. One name each, in both
    /// directions, for the reason that killed the `halton` alias in `aporia_search::Strategy`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Demand => "demand",
            Self::Withhold => "withhold",
            Self::DemandAndWithhold => "demand-and-withhold",
        }
    }

    /// Exactly the names [`Resolution::name`] produces, so a refusal can never list a vocabulary the
    /// parser has stopped accepting.
    #[must_use]
    pub fn names() -> [&'static str; 4] {
        [
            Self::Current.name(),
            Self::Demand.name(),
            Self::Withhold.name(),
            Self::DemandAndWithhold.name(),
        ]
    }

    /// Parse a variant name. An unknown name is `None` and every caller refuses it: a resolution rule
    /// that fell back to a default would re-measure a published experiment without saying so.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "current" => Self::Current,
            "demand" => Self::Demand,
            "withhold" => Self::Withhold,
            "demand-and-withhold" => Self::DemandAndWithhold,
            _ => return None,
        })
    }

    /// Whether this variant bisects quiet cells that are too coarse to certify.
    #[must_use]
    pub fn demands(self) -> bool {
        matches!(self, Self::Demand | Self::DemandAndWithhold)
    }

    /// Whether this withholds certification from a quiet cell that is too coarse to certify.
    #[must_use]
    pub fn withholds(self) -> bool {
        matches!(self, Self::Withhold | Self::DemandAndWithhold)
    }
}

/// What the instrument measures a leaf's *adequacy* against, when a [`Resolution`] demands one.
///
/// The two candidates are the two things a quiet coarse leaf can be quiet for, and E1.5's whole design
/// turns on them coming apart. [`Resolution`] asks a question about geometry — how big is the cell you
/// are signing off — and this axis asks a question about evidence — how many of the run's evaluations
/// actually landed inside it. A leaf bisected to the frozen bar and holding exactly the sample floor
/// passes both rules; a leaf that holds forty evaluations in half the domain passes the size rule and
/// fails nothing, while a leaf that holds four in a quarter of it fails the density rule and looks
/// resolved by size. Which of the two the instrument should condition certification on is a measurement,
/// not a preference, and an arm exists for each.
///
/// [`Certify::Size`] is the default and the committed reading: it is exactly the predicate every
/// published row was labelled with, and a new variant must leave its answers where they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Certify {
    /// A leaf is uncertifiable while it is coarser than [`Policy::certify_share`] of its root — the
    /// reading [`Policy::coarse`] implements and every committed measurement used.
    Size,
    /// A leaf is uncertifiable while its evaluations-per-domain-volume is below
    /// [`Policy::certify_density`]: the space was measured, but not densely enough to say anything
    /// about a region of the size this instrument claims at.
    Density,
}

impl Certify {
    /// Every variant, with the committed reading first for the reason [`Resolution::ALL`] gives.
    pub const ALL: [Certify; 2] = [Certify::Size, Certify::Density];

    /// The names a plan, a protocol file and an archive use for a variant. One name each, in both
    /// directions.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Size => "size",
            Self::Density => "density",
        }
    }

    #[must_use]
    pub fn names() -> [&'static str; 2] {
        [Self::Size.name(), Self::Density.name()]
    }

    /// Parse a variant name; an unknown name is `None` and every caller refuses it.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "size" => Self::Size,
            "density" => Self::Density,
            _ => return None,
        })
    }
}
