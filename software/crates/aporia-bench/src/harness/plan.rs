//! The plan: what a run was asked to do, and the provenance that lets an archive name its measurement.

use aporia_boundary::Trust;
use aporia_search::{Config, Strategy};
use aporia_store::Json;

/// What a run *was*, as distinct from what it measured: the pre-registration it came from, and the
/// identity its plan and corpus digest to.
///
/// This is carried on the plan because an archive has to be recognisable on its own. A directory of
/// findings that cannot say which measurement it belongs to is why two experiments could write into one
/// namespace until a pre-run guard was bolted on; the guard can only be exact if the bytes it compares
/// name the measurement rather than describing the machine. It is deliberately *not* part of the
/// measurement identity: `plan_json` writes none of these fields, so recording which protocol produced a
/// run cannot rename the run.
#[derive(Clone, Debug, Default)]
pub struct Provenance {
    /// The frozen file's `id`, when the run came from one.
    pub protocol: Option<String>,
    /// Which arm of it. An arm is a measurement, and a directory that cannot say which arm it holds
    /// cannot refuse a second arm of the same protocol into the same place.
    pub arm: Option<String>,
    /// The digest of the protocol file's bytes, so an edit to a freeze shows up in an archive written
    /// afterwards rather than in a reader's memory of what the file said.
    pub protocol_digest: Option<String>,
    /// Whether this document was produced by `--pilot` — the freeze's own reduced scope rather than the
    /// experiment. Written only when true, so a full run's bytes are unchanged by the existence of the
    /// option: a pilot document is a document about the plumbing, and the field exists for the reader
    /// who would otherwise mistake one for the measurement.
    pub pilot: bool,
    /// The identity a results document from this plan and this entry list would carry. Recorded per
    /// archive because it is the one value that says "these bytes are that measurement".
    pub measurement_identity: Option<String>,
}

/// What a run is allowed to cost, and how often it is repeated.
#[derive(Clone, Debug)]
pub struct Plan {
    pub budgets: Vec<u64>,
    pub strategies: Vec<Strategy>,
    pub seeds: Vec<u64>,
    /// Points per axis for the ground-truth verification grid.
    pub grid: usize,
    /// Oracle calls allowed per counterexample minimisation.
    pub minimise_budget: u64,
    pub probe_every: u64,
    pub calibrate_every: u64,
    pub refine_every: u64,
    pub numerical_every: u64,
    /// Every nth base point is re-run with each declared symmetric parameter pair swapped, so a
    /// `check symmetric(...)` is actually tested rather than declared and never checked. Costs one
    /// evaluation per declared pair per firing; a model declaring no symmetry pays nothing, which is
    /// why this is on by default.
    pub symmetric_every: u64,
    /// Every nth base point is also run through the independent double-double reference evaluator,
    /// which is what makes the Differential channel exist during a measurement. Costs one reference
    /// evaluation per firing — the reference path is several times slower per step than the runtime —
    /// so it is a rate rather than a flag, and the rate is recorded in the plan the results carry.
    pub differential_every: u64,
    /// Evidence channels whose readings this plan drops, for an ablation arm.
    ///
    /// Empty by default, which is the full instrument. The list is part of `to_json`, so it is part of
    /// the measurement identity: an ablation arm cannot overwrite the arm it was compared against, and
    /// a results file says which channels its numbers were produced with. Recorded as names rather
    /// than as a mask for the same reason the campaign records them as names — an archive is read by a
    /// person too.
    pub ablate: Vec<aporia_evidence::Channel>,
    /// Which trust rule this plan labels under.
    ///
    /// A plan field rather than a CLI flag, because the rule decides what a row means: two runs of one
    /// corpus whose leaves were trusted on different evidence are two experiments, and a variant that
    /// only existed in the arguments a person typed would leave their results documents identical in
    /// every field that names a measurement. [`Trust::Current`] is the policy that produced every
    /// committed number here, and [`plan_json`] writes no field for it, which is the only way both
    /// halves of the requirement can hold at once: the default reproducing its own identity, and a
    /// variant naming itself.
    pub trust: Trust,
    /// Which rule this plan applies to a leaf's *scale* before certifying it. See
    /// [`aporia_boundary::Resolution`].
    ///
    /// A plan field for the same reason [`Plan::trust`] is one, and with the same obligation: the rule
    /// changes what a row means, so it travels into the recorded configuration, into the measurement
    /// identity whenever it is not the default, and into the archive directory name. E1.3b is the
    /// precedent — the one arm that reached zero certified-over-true volume got there by trusting
    /// nothing at all, and that would have been indistinguishable from an arm that reached zero by
    /// finding the violation, had the rule not been in the bytes that name the measurement.
    pub resolution: aporia_boundary::Resolution,
    /// The scale certification is withheld below, as a fraction of the root cell's volume. Read only
    /// when [`Plan::resolution`] is not `Current`, and part of the identity whenever it is: two arms
    /// that hold themselves to different resolutions are not the same experiment, and a bar that
    /// travelled nowhere could be moved after the run without any document noticing.
    pub certify_share: f64,
    /// Which quantity [`Plan::resolution`] measures a leaf's adequacy against: its scale or the density
    /// of evidence inside it. See [`aporia_boundary::Certify`].
    ///
    /// The same obligation as the two axes above it, and for the same reason: it changes what a row
    /// claims, so it is recorded in the configuration, in the identity whenever it is not the default,
    /// and in the archive directory. `Certify::Size` is the reading every committed row was labelled
    /// with, and an E1.5 arm that withholds on density is a different measurement from an E1.4 arm that
    /// withheld on size even when the two agree leaf for leaf.
    pub certify: aporia_boundary::Certify,
    /// The evaluations per domain-volume a leaf must hold to be certified under [`Plan::certify`] =
    /// [`aporia_boundary::Certify::Density`]. Part of the identity whenever the plan is not the
    /// committed one, exactly as [`Plan::certify_share`] is: a bar that travelled nowhere could be
    /// moved after the run without any document noticing.
    pub certify_density: f64,
    /// Where per-entry archives go. Left empty, the harness skips archiving: the archives are the
    /// expensive part of a run and their numbers do not change the search.
    pub archive_dir: std::path::PathBuf,
    /// Which pre-registration and which measurement this plan's archives belong to. Never written into
    /// the plan section, so it cannot move an identity: it is what a directory is recognised by, not
    /// what a row means.
    pub provenance: Provenance,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            budgets: vec![60, 120, 250, 500, 1000],
            // E1's four arms. Adding the level-set baseline changes what a default plan measures, and
            // therefore its measurement identity: a rerun of the ladder cannot overwrite the runs that
            // were measured before the competitor existed, and the name says so.
            strategies: vec![
                Strategy::Adaptive,
                Strategy::LevelSet,
                Strategy::Stratified,
                Strategy::Random,
            ],
            seeds: vec![1],
            grid: 33,
            minimise_budget: 4_000,
            probe_every: 7,
            calibrate_every: 25,
            refine_every: 40,
            numerical_every: 11,
            symmetric_every: 1,
            // Off in the ladder, on in `explain` and on demand via `--differential-every`.
            //
            // Measured by A/B on the two controls at budgets 160 and 640, seeds 1,2,3, identical in
            // every other respect: with the rate at 0, 3 of 9 spring sweeps and 7 of 9 projectile
            // sweeps are suspicion-free at some budget; with the rate at 11 that falls to 0 of 9 and
            // 2 of 9. Not because the channel's evidence is loud -- its items calibrate to strength
            // 0.000 on these models, and moving the channel's noise floor over four orders changed
            // nothing at all, two runs came out byte-identical. Because every reference evaluation
            // is charged to the budget, so the same seed walks a different sample path and different
            // cells end up holding the single loud numerical reading that the corroboration rule
            // already refuses to call suspicious on its own.
            //
            // The finding is methodological and it applies to any evidence channel that costs
            // evaluations: control cleanliness in this build is sensitive to sampling trajectory,
            // not only to evidence semantics. Keeping the rate off by default means the published
            // ladder stays comparable with the runs before the channel existed, and the flag makes
            // the trade measurable by anyone with one command.
            differential_every: 0,
            // The full instrument: an ablation arm names the channels it drops.
            ablate: Vec::new(),
            // Today's rule, the one every committed measurement in `benchmarks/results/` was labelled
            // under. A plan that wants another variant says so, and its identity says so with it.
            trust: Trust::Current,
            // The semantics every committed row in `benchmarks/results/` was labelled under, and the
            // bar it would have been measured against had any of them asked the question. Both are
            // inert here: the bar is read only by a rule that is switched off.
            resolution: aporia_boundary::Resolution::Current,
            certify_share: aporia_boundary::Policy::default().certify_share,
            certify: aporia_boundary::Certify::Size,
            certify_density: aporia_boundary::Policy::default().certify_density,
            archive_dir: std::path::PathBuf::new(),
            provenance: Provenance::default(),
        }
    }
}

impl Plan {
    /// The campaign configuration this plan runs: the one place a plan becomes the thing that measures.
    ///
    /// Public because a test that wants the real ladder otherwise hand-copies these rates into a
    /// `Config`, and a copy is a second definition of the experiment that silently drifts from the
    /// first. A caller that wants to know what a variant does to a campaign asks *this* function, so the
    /// answer is the one a run would have produced.
    pub fn config(&self, strategy: Strategy, budget: u64, seed: u64) -> Config {
        // The trust rule the plan names, materialised onto the default thresholds. Under
        // `Trust::Current` this is `Policy::default()` exactly, which is what makes the default variant
        // a reproduction rather than a re-implementation.
        let mut policy = self.trust.policy();
        // The second axis a plan may move, set in the same place for the same reason: this is where a
        // plan becomes the thing that measures, so a rule that reached the campaign by another route
        // would be a second definition of the experiment. Under [`aporia_boundary::Resolution::Current`]
        // both fields hold what `Policy::default()` already holds, which is why a default plan still
        // writes the bytes that named a committed measurement.
        policy.resolution = self.resolution;
        policy.certify_share = self.certify_share;
        policy.certify = self.certify;
        policy.certify_density = self.certify_density;
        Config {
            budget,
            strategy,
            seed,
            probe_every: self.probe_every,
            policy,
            calibrate_every: self.calibrate_every,
            numerical_every: self.numerical_every,
            symmetric_every: self.symmetric_every,
            differential_every: self.differential_every,
            // Relative calibration, as every published measurement was made.
            absolute_differential: false,
            refine_every: self.refine_every,
            max_steps_per_evaluation: 2_000_000,
            // The ablation arm, applied to the campaign's configuration and nowhere else: it silences
            // readings, never evaluations, so every arm of a comparison runs the same points at the
            // same cost. See `aporia_search::Config::silenced`.
            silenced: self.ablated(),
        }
    }

    /// The channel mask for this plan's ablation list.
    #[must_use]
    pub fn ablated(&self) -> u8 {
        let mut mask = 0u8;
        for channel in &self.ablate {
            mask |= 1u8 << channel.index();
        }
        mask
    }

    /// Read a plan back from the JSON [`plan_json`] writes.
    ///
    /// Round-tripping matters because the frozen protocol files in `benchmarks/protocols/` are the
    /// definition an experiment runs from, and a reader that accepts a partial object would let a
    /// typo (`"budget"`, `"seed"`, `"caliberate_every"`) silently fall back to a default — which is
    /// a measurement of an experiment nobody specified. So every field is required by name and every
    /// unknown field is refused. `archive_dir` is not in the document, because where a run writes is
    /// not part of what it measures.
    #[expect(
        clippy::too_many_lines,
        reason = "one strict reader for one object: the closures that read a count, a list and a name \
                  are the refusal machinery, and lifting the field list out of this function would put \
                  the requirement that every field is named somewhere other than where the fields are \
                  read"
    )]
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let Json::Obj(fields) = value else {
            return Err("a plan must be an object".to_string());
        };
        let known = [
            "budgets",
            "strategies",
            "seeds",
            "grid_per_axis",
            "minimise_budget",
            "ablate",
            "probe_every",
            "numerical_every",
            "differential_every",
            "symmetric_every",
            "refine_every",
            "calibrate_every",
            "trust",
            "resolution",
            "certify_share",
            "certify",
            "certify_density",
        ];
        for (name, _) in fields {
            if !known.contains(&name.as_str()) {
                return Err(format!("plan: unknown field {name:?}"));
            }
        }
        let at = |key: &str| -> Result<&Json, String> {
            fields
                .iter()
                .find(|(name, _)| name.as_str() == key)
                .map(|(_, value)| value)
                .ok_or_else(|| format!("plan: {key} is missing"))
        };
        let count = |key: &str| -> Result<u64, String> {
            at(key)?
                .as_u64()
                .ok_or_else(|| format!("plan: {key} needs a whole number"))
        };
        let items = |key: &str| -> Result<&[Json], String> {
            at(key)?
                .as_array()
                .ok_or_else(|| format!("plan: {key} needs a list"))
        };
        let list = |key: &str| -> Result<Vec<u64>, String> {
            items(key)?
                .iter()
                .map(|item| {
                    item.as_u64()
                        .ok_or_else(|| format!("plan: {key} holds {}", item.to_compact()))
                })
                .collect()
        };
        let names = |key: &str| -> Result<Vec<String>, String> {
            items(key)?
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| format!("plan: {key} holds {}", item.to_compact()))
                })
                .collect()
        };
        let budgets = list("budgets")?;
        if budgets.is_empty() || budgets.contains(&0) {
            return Err("plan: budgets must be non-empty and every budget above zero".to_string());
        }
        let strategies = plan_strategies(&names("strategies")?)?;
        let seeds = list("seeds")?;
        if seeds.is_empty() {
            return Err("plan: seeds must be non-empty".to_string());
        }
        let grid = count("grid_per_axis")?;
        if grid < 3 {
            return Err(
                "plan: grid_per_axis must be at least 3 so the domain edges are covered"
                    .to_string(),
            );
        }
        let ablate = plan_channels(&names("ablate")?, "plan")?;
        // The one field this reader accepts in its absence, and the reason is what the reader reads:
        // published documents as well as protocol files. Every results file in `benchmarks/results/`
        // predates named variants, and none of them could have been labelled under any rule but the
        // current one, so absence there is a fact about history rather than a value to be guessed. A
        // name it does not know is refused, because a document whose rule is a typo is a document whose
        // measurement is unknown. Where a file *is* obliged to state a rule is a frozen
        // [`Protocol::SCHEMA_V2`] arm, in [`Protocol::from_json`] — a pre-registration has no history to
        // fall back on.
        let trust = match at("trust") {
            Err(_) => Trust::Current,
            Ok(value) => {
                let text = value
                    .as_str()
                    .ok_or_else(|| "plan: trust needs a variant name".to_string())?;
                Trust::parse(text).ok_or_else(|| {
                    format!(
                        "plan: unknown trust variant {text:?}; this tool knows {}",
                        Trust::names().join(", ")
                    )
                })?
            }
        };
        // The second rule a plan may name, read the same way and for the same reason: absence means the
        // semantics that produced every committed document in this repository, presence means a name
        // this tool has to know. A pre-registration is obliged to state it, in
        // [`Protocol::SCHEMA_V3`].
        let resolution = match at("resolution") {
            Err(_) => aporia_boundary::Resolution::Current,
            Ok(value) => {
                let text = value
                    .as_str()
                    .ok_or_else(|| "plan: resolution needs a variant name".to_string())?;
                aporia_boundary::Resolution::parse(text).ok_or_else(|| {
                    format!(
                        "plan: unknown resolution variant {text:?}; this tool knows {}",
                        aporia_boundary::Resolution::names().join(", ")
                    )
                })?
            }
        };
        // A fraction rather than a name, and read even when the rule above leaves it inert: a plan that
        // records the scale it was measured against says nothing different when the rule is off, and
        // cannot be re-read afterwards as a different experiment when it is not.
        let certify_share = match at("certify_share") {
            Err(_) => aporia_boundary::Policy::default().certify_share,
            Ok(value) => value
                .as_f64()
                .filter(|share| *share > 0.0 && *share <= 1.0)
                .ok_or_else(|| {
                    "plan: certify_share needs a fraction of the root cell, in (0, 1]".to_string()
                })?,
        };
        // The criterion the scale rule measures adequacy against. Absent means `Size`, which is the
        // reading every committed row was labelled with, and an unknown name is a refusal rather than
        // a fallback for the reason given above.
        let certify = match at("certify") {
            Err(_) => aporia_boundary::Certify::Size,
            Ok(value) => {
                let text = value
                    .as_str()
                    .ok_or_else(|| "plan: certify needs a criterion name".to_string())?;
                aporia_boundary::Certify::parse(text).ok_or_else(|| {
                    format!(
                        "plan: unknown certify criterion {text:?}; this tool knows {}",
                        aporia_boundary::Certify::names().join(", ")
                    )
                })?
            }
        };
        // Read even when the criterion above is the inert one, for the same reason the share is: a
        // plan that records the bar it was measured against cannot be re-read afterwards as a
        // different experiment.
        let certify_density = match at("certify_density") {
            Err(_) => aporia_boundary::Policy::default().certify_density,
            Ok(value) => value
                .as_f64()
                .filter(|density| *density > 0.0 && density.is_finite())
                .ok_or_else(|| {
                    "plan: certify_density needs evaluations per domain volume, a finite number \
                     above zero"
                        .to_string()
                })?,
        };
        Ok(Self {
            budgets,
            strategies,
            seeds,
            grid: grid as usize,
            minimise_budget: count("minimise_budget")?,
            probe_every: count("probe_every")?,
            calibrate_every: count("calibrate_every")?,
            refine_every: count("refine_every")?,
            numerical_every: count("numerical_every")?,
            symmetric_every: count("symmetric_every")?,
            differential_every: count("differential_every")?,
            ablate,
            trust,
            resolution,
            certify_share,
            certify,
            certify_density,
            archive_dir: std::path::PathBuf::new(),
            // Provenance is not readable from a plan section and must not be defaulted from one: a
            // document that claimed a protocol it was never run under would then be believed.
            provenance: Provenance::default(),
        })
    }
}

/// The strategy names a plan section may carry, refused by name rather than defaulted.
///
/// This is deliberately a second, stricter reader beside `cli::parse_strategies`: a command line can
/// accept `--strategies adaptive,adaptive` as a no-op, but a frozen protocol file that repeats an arm
/// is a file that does not say what it measures, so the plan reader checks emptiness here rather than
/// leaving it to the caller.
fn plan_strategies(names: &[String]) -> Result<Vec<Strategy>, String> {
    let out = names
        .iter()
        .map(|text| {
            Strategy::parse(text).ok_or_else(|| {
                format!(
                    "plan: unknown strategy {text:?}; this tool knows {}",
                    Strategy::names().join(", ")
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if out.is_empty() {
        return Err("plan: strategies must name at least one strategy".to_string());
    }
    if out.len() != names.len() {
        return Err("plan: strategies repeats a strategy".to_string());
    }
    Ok(out)
}

/// The channel names an arm may silence, by the vocabulary of the type that owns them.
///
/// The rules a frozen file has to satisfy are stricter than the command line's: a repeated name is a
/// defect in the file rather than a no-op, and an arm that silences all five channels would report a
/// domain of TRUSTED cells built on nothing, which is why 0034 refused it at the CLI and why the
/// reader refuses it here too.
pub(super) fn plan_channels(
    names: &[String],
    site: &str,
) -> Result<Vec<aporia_evidence::Channel>, String> {
    let mut out = Vec::new();
    for text in names {
        let Some(channel) = aporia_evidence::Channel::parse(text) else {
            return Err(format!(
                "{site} does not know the channel {text:?}; the names are {}",
                aporia_evidence::Channel::names().join(", ")
            ));
        };
        if out.contains(&channel) {
            return Err(format!("{site} silences the same channel twice"));
        }
        out.push(channel);
    }
    if out.len() == aporia_evidence::Channel::ALL.len() {
        return Err(format!(
            "{site} silences every channel, and an instrument with no evidence has nothing to \
             search on"
        ));
    }
    Ok(out)
}
