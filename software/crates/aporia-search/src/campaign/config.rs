//! The campaign's configuration: budgets, cadences and the atlas policy it runs under.

use crate::plan::Strategy;
use aporia_boundary::Policy;

/// Everything a campaign needs to be told before it starts.
#[derive(Clone, Debug)]
pub struct Config {
    /// Model evaluations allowed, probes included.
    pub budget: u64,
    pub strategy: Strategy,
    pub seed: u64,
    /// Evaluate the full axis-probe star every nth base point. Probes are what make the sensitivity
    /// and behavioural channels available during the search, and they cost evaluations, so the rate
    /// is a declared trade rather than a detail. Zero disables probing entirely.
    pub probe_every: u64,
    pub policy: Policy,
    /// Refit the calibrator and the channel correlation every nth evaluation.
    pub calibrate_every: u64,
    /// Re-run the model in f32 every nth base point and record the comparison. Costs one evaluation
    /// per run, so it is off by default.
    pub numerical_every: u64,
    /// Re-run the model through the independent double-double reference path every nth base point,
    /// and record where the two implementations disagree.
    ///
    /// This is the Differential channel: a different program, in a different crate, with deliberately
    /// duplicated arithmetic, computing the same answer (`aporia_numerics::reference`). The f32
    /// comparison above asks "does the answer depend on the precision I chose"; this one asks "do two
    /// implementations agree", which is a different question and is the evidence the spec's fifth
    /// channel names.
    ///
    /// It costs one reference evaluation per firing, and the reference path is several times slower
    /// than the runtime, so the rate is a declared cost. Off by default for library callers; the
    /// benchmark sets a rate, because a channel that never fires is not a channel.
    pub differential_every: u64,
    /// Score a reference-path disagreement above the precision gap by its size alone, instead of by
    /// how unusual it is among the run's other disagreements.
    ///
    /// A relative strength cannot see a model that is wrong *everywhere by the same amount*: the
    /// median of its readings is the error itself, and the excess over it is zero. `aporia run` turns
    /// this on; it is off here because the published ladder's differential readings were calibrated
    /// the other way and would not reproduce. Recorded in the archive's config only when set, so a
    /// run that did not use it is byte-for-byte what it was.
    pub absolute_differential: bool,
    /// Re-run a base point with each declared symmetric parameter pair swapped, every nth base
    /// point. Costs one evaluation per declared pair per firing, and is charged.
    ///
    /// Zero for a model that declares no symmetry costs nothing, because there is nothing to swap:
    /// the rate is only paid by models that ask for the check.
    pub symmetric_every: u64,
    /// Relabel and refine the atlas every nth evaluation.
    pub refine_every: u64,
    pub max_steps_per_evaluation: u64,
    /// Channels whose readings are dropped before they can influence anything, as a bitmask over
    /// [`aporia_evidence::Channel::index`].
    ///
    /// This is the ablation control, and what it does *not* do is the point. It silences evidence, not
    /// evaluations: a silenced channel's probe star still runs and is still charged, so two arms of an
    /// ablation spend exactly the same budget on exactly the same points and differ only in what the
    /// instrument was allowed to conclude from them. Removing the evaluations too would change which
    /// cells the search reaches, which makes the arms incomparable — skipping the evaluations as well
    /// is a different experiment with a different cost basis, so it is not a mode of this mask.
    ///
    /// The mask is recorded in [`Config::json`], so an archive says which arm produced its numbers.
    /// Zero, the default, consults every channel the rest of the config turns on.
    pub silenced: u8,
}

impl Config {
    /// Which trust rule this configuration labels under, read out of the policy it carries.
    ///
    /// An accessor rather than a second field, for the reason the effective channel bar is a maximum:
    /// a `Config` that could state a variant beside a policy that also states one would be measured
    /// under whichever of the two the label path happened to read.
    #[must_use]
    pub fn trust(&self) -> aporia_boundary::Trust {
        self.policy.trust
    }

    /// Silence one channel's readings for this configuration.
    #[must_use]
    pub fn without(mut self, channel: aporia_evidence::Channel) -> Self {
        self.silenced |= 1u8 << channel.index();
        self
    }

    /// True when this configuration drops that channel's readings.
    #[must_use]
    pub fn is_silenced(&self, channel: aporia_evidence::Channel) -> bool {
        self.silenced & (1u8 << channel.index()) != 0
    }

    /// Every channel this configuration is allowed to consult, in [`Channel::ALL`] order.
    #[must_use]
    pub fn consulted(&self) -> Vec<aporia_evidence::Channel> {
        aporia_evidence::Channel::ALL
            .into_iter()
            .filter(|c| !self.is_silenced(*c))
            .collect()
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            budget: 4000,
            strategy: Strategy::Adaptive,
            seed: 0x6170_6f72_6961_0001,
            probe_every: 4,
            policy: Policy::default(),
            calibrate_every: 250,
            numerical_every: 0,
            differential_every: 0,
            absolute_differential: false,
            symmetric_every: 1,
            refine_every: 64,
            max_steps_per_evaluation: 20_000_000,
            silenced: 0,
        }
    }
}

impl Config {
    #[must_use]
    pub fn with_strategy(mut self, s: Strategy) -> Self {
        self.strategy = s;
        self
    }

    #[must_use]
    pub fn with_budget(mut self, b: u64) -> Self {
        self.budget = b;
        self
    }

    #[must_use]
    pub fn with_seed(mut self, s: u64) -> Self {
        self.seed = s;
        self
    }

    /// The configuration as data, for whatever records the run: an archive's manifest, a results
    /// document, a report.
    ///
    /// This used to return a `String` that every caller immediately parsed back into a value, which
    /// meant a config could only be stored by way of a format that might fail -- and both callers wrote
    /// `unwrap_or(Json::Null)` on that parse, so a failure would have archived an empty configuration
    /// about a run that had all of one. Building the value directly removes the fallible step, and with
    /// it the invented default.
    ///
    /// `max_steps_per_evaluation` is in here because it is part of what the run was: a campaign cut
    /// off at two million steps per point is a different experiment from one allowed twenty. It
    /// matches the archived execution guard (`aporia_store`'s `exec` block), which is the same number
    /// seen from the other end.
    #[must_use]
    pub fn json(&self) -> aporia_store::Json {
        use aporia_store::Json;
        let mut fields = vec![
            ("budget", Json::count(self.budget)),
            ("strategy", Json::text(self.strategy.name())),
            ("seed", Json::count(self.seed)),
            ("probe_every", Json::count(self.probe_every)),
            ("calibrate_every", Json::count(self.calibrate_every)),
            ("numerical_every", Json::count(self.numerical_every)),
            ("differential_every", Json::count(self.differential_every)),
            ("symmetric_every", Json::count(self.symmetric_every)),
            ("refine_every", Json::count(self.refine_every)),
            (
                "max_steps_per_evaluation",
                Json::count(self.max_steps_per_evaluation),
            ),
            (
                // Named channels, not the bitmask: an archive is read by a person as well as by
                // `compare`, and `silenced: 12` says nothing about which evidence was withheld.
                "silenced",
                Json::Arr(
                    aporia_evidence::Channel::ALL
                        .into_iter()
                        .filter(|c| self.is_silenced(*c))
                        .map(|c| Json::text(c.name().to_string()))
                        .collect(),
                ),
            ),
            (
                "atlas",
                Json::object(vec![
                    ("suspicious_mean", Json::number(self.policy.suspicious_mean)),
                    ("suspicious_peak", Json::number(self.policy.suspicious_peak)),
                    (
                        "min_samples",
                        Json::count(u64::from(self.policy.min_samples)),
                    ),
                    (
                        "min_channels",
                        Json::count(u64::from(self.policy.min_channels)),
                    ),
                    (
                        "suspicious_channels",
                        Json::count(u64::from(self.policy.suspicious_channels)),
                    ),
                    ("max_depth", Json::count(u64::from(self.policy.max_depth))),
                    // Which trust rule produced these labels, by name. An archive is opened by a
                    // person as well as by `compare`, and `min_channels: 1` next to a run that was
                    // labelled under a rule demanding two would describe the policy's floor while the
                    // measurement used the variant's. Both numbers are therefore recorded: the floor
                    // the caller set, the bar that was actually applied, and the rule that raised it.
                    ("trust", Json::text(self.policy.trust.name())),
                    (
                        "min_channels_required",
                        Json::count(u64::from(self.policy.min_channels_required())),
                    ),
                    (
                        "blocks_non_finite",
                        Json::Bool(self.policy.blocks_non_finite()),
                    ),
                    // The scale axis, named beside the rule that decides a leaf's trustworthiness.
                    // Recorded whether or not it is the default, because an archive is the bytes a
                    // reported number is later opened from and a reader should not have to infer that
                    // an absent field meant the semantics that existed first. The measurement identity
                    // still carries this only when it moved (`plan_json`), so provenance is complete
                    // without renaming a committed measurement, and the runner's namespace guard reads
                    // an older manifest's silence as exactly that default.
                    ("resolution", Json::text(self.policy.resolution.name())),
                    ("certify_share", Json::number(self.policy.certify_share)),
                    // Which quantity the scale rule measures adequacy against, and the density it
                    // demands when the answer is "evidence". Recorded unconditionally for the same
                    // reason the two lines above are: an archive should not make a reader infer that
                    // an absent field meant the semantics that existed first.
                    ("certify", Json::text(self.policy.certify.name())),
                    ("certify_density", Json::number(self.policy.certify_density)),
                ]),
            ),
        ];
        if self.absolute_differential {
            // Only when set: a run that did not use it is described by exactly the bytes it always
            // had, and a reader sees the field precisely when it changed the result.
            fields.push(("absolute_differential", Json::Bool(true)));
        }
        Json::object(fields)
    }
}
