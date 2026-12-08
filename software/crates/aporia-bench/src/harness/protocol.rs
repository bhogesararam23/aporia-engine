//! The frozen protocol: arms, pilot scope and the freeze a run can be checked against.

use super::plan::{Plan, plan_channels};
use aporia_boundary::Trust;
use aporia_store::Json;

/// One arm of a [`Protocol`]: a name, the channels that arm was blind to, and the trust rule that
/// labelled its leaves.
#[derive(Clone, Debug)]
pub struct ProtocolArm {
    pub name: String,
    pub ablate: Vec<aporia_evidence::Channel>,
    /// Which rule decided what this arm was allowed to call trusted.
    ///
    /// Carried per arm and not per plan under [`Protocol::SCHEMA_V2`], exactly as the mask is, because
    /// the arms of this protocol are a grid of two declared axes: an arm that did not state its trust
    /// rule would be a different measurement from the arm beside it and would say so nowhere in the
    /// file that froze it.
    pub trust: Trust,
    /// Which scale rule this arm certified under, carried per arm under [`Protocol::SCHEMA_V3`] for the
    /// same reason the mask and the trust rule are: the arms of this protocol are a grid of declared
    /// axes, and an arm that did not state its resolution rule would be a different measurement from
    /// the one beside it and would say so nowhere in the file that froze it.
    ///
    /// `Current` under both earlier schemas, which is what makes those files keep meaning what they
    /// said.
    pub resolution: aporia_boundary::Resolution,
    /// Which quantity this arm's scale rule measures adequacy against, carried per arm under
    /// [`Protocol::SCHEMA_V4`] for the same reason the two axes above it are.
    ///
    /// [`aporia_boundary::Certify::Size`] under every earlier schema, which is what makes those files
    /// keep meaning what they said: E1.4's four arms withheld and demanded on *scale*, and no later
    /// reader can re-label those bytes as a density experiment.
    pub certify: aporia_boundary::Certify,
}

/// The scope the infrastructure pilot may run, as the freeze that owns it wrote it.
///
/// Every field is a *subset* check against the frozen plan and the frozen entry lists, which is what
/// makes `--pilot` safe next to a protocol that refuses every other flag shaping a measurement: a pilot
/// can be smaller than its experiment in exactly the four dimensions the experiment already declared,
/// and in nothing else. `checks` names what the pilot establishes — determinism, namespace separation,
/// equal charged cost, replay — so that a run which measured something else cannot be presented as the
/// pilot this file asked for.
#[derive(Clone, Debug)]
pub struct Pilot {
    pub arms: Vec<String>,
    pub entries: Vec<String>,
    pub budgets: Vec<u64>,
    pub seeds: Vec<u64>,
    pub checks: Vec<String>,
}

/// Who produced a measurement, when it came from a frozen protocol file rather than from a command
/// line. Recorded in the results document and deliberately *not* in the measurement identity: the
/// identity is the plan and the corpus, and two protocol files that state the same plan measure the
/// same experiment.
#[derive(Clone, Debug)]
pub struct Frozen {
    pub id: String,
    pub arm: String,
    pub question: String,
    /// The digest of the protocol *file* this arm came from, or `None` when the protocol was
    /// assembled from a value in memory and has no bytes to point at. Provenance rather than
    /// identity: `id` and `arm` say which pre-registration was followed, and this says which
    /// **version** of it — the deciding fields of a pre-registration live in prose the identity
    /// deliberately does not hash, so without a digest a metric edited after the run would be
    /// indistinguishable from a metric that was frozen.
    pub protocol_digest: Option<String>,
    /// Whether the run was the freeze's own pilot rather than the experiment. `--pilot` sets it; a
    /// protocol's `arm()` never does, so a document can only claim to be a pilot if the command that
    /// wrote it asked for the reduced scope by name.
    pub pilot: bool,
}

/// An experiment specified in full before its corpus or its arms existed, as
/// `benchmarks/protocols/<id>.json` holds it and as the runner reads it.
///
/// The point of making the protocol a file the runner *must* read is that a pre-registration nobody
/// executes is decoration: with `--plan`, the frozen budgets, seeds, rates, entry list and arm masks
/// cannot drift from the run that cites them, and a results document says which protocol and which
/// arm wrote it.
///
/// Strictness is asymmetric on purpose. Inside `plan` every field is required and unknown fields are
/// refused, because a silent default there changes what is measured. At the top level the reader
/// requires the sections that decide a result — the arms, the entries, and the primary metric with
/// its decision rule — and ignores the prose that explains them.
#[derive(Clone, Debug)]
pub struct Protocol {
    /// Which schema this file declared, kept because what a file is *obliged* to state is a property of
    /// its version and a reader — or a test — has to be able to ask which obligations this one carries.
    /// It is not in the measurement identity: two protocol files that state the same plan measure the
    /// same experiment whatever they call themselves.
    pub schema: String,
    pub id: String,
    pub question: String,
    pub plan: Plan,
    pub arms: Vec<ProtocolArm>,
    pub entries: Vec<String>,
    /// Which of them the file declares resolvable, and which sub-granular, as an
    /// [`Protocol::SCHEMA_V2`] file must say. Empty for a schema-1 file, whose meaning predates the
    /// distinction and whose committed rows must not be re-sorted by a rule invented afterwards.
    ///
    /// The instrument checks the two lists against its own reachability arithmetic at load time, in one
    /// direction: an entry named resolvable that the atlas cannot enclose is refused, because that is
    /// the mistake 0038 found — a condition scored on rows the partition could never have resolved. The
    /// other direction is *not* refused. An entry the file expects to be unresolvable and the instrument
    /// finds enclosed is a finding about 0038's account, and refusing the run for it would be the
    /// experiment editing its own control set to keep the story.
    pub resolvable: Vec<String>,
    pub sub_granular: Vec<String>,
    /// Which entries the file declares controls, as a [`Protocol::SCHEMA_V3`] file must say.
    ///
    /// Empty under the earlier schemas. The set exists because E1.3b froze a fourth quantity — control
    /// cleanliness, suspicious volume on an entry that declares no region — and then ran a list of
    /// entries none of which was marked as a control, so the metric had no rows and could only be
    /// reported as unmeasurable. A `/3` file is refused if it cannot name one, because a quantity that
    /// its own run list cannot produce was never a quantity to freeze in the first place.
    ///
    /// Checked against the corpus as well as against the run list: an entry in this set must carry
    /// `control: true` and no declared region, or it is not a control in the sense the metric means.
    pub control: Vec<String>,
    /// The reduced scope the infrastructure pilot is permitted to run, `Some` only under
    /// [`Protocol::SCHEMA_V4`]. See [`Pilot`].
    pub pilot: Option<Pilot>,
    /// The first 16 hex digits of the SHA-256 of the file's bytes, set by `load` and absent for a
    /// protocol built by `from_json`, which has no file. It travels into every results document that
    /// arm writes, so an edit to a frozen pre-registration is visible as a different digest rather
    /// than as a silent change of meaning.
    pub digest: Option<String>,
}

impl Protocol {
    pub const SCHEMA: &'static str = "aporia.protocol/1";
    /// A protocol whose arms state a trust rule beside a channel mask.
    ///
    /// A second version rather than a looser reader, because the difference is in what a file is
    /// *obliged* to say: an `/1` arm states a mask and inherits the rule every committed measurement
    /// used, and the frozen files of that shape must keep meaning what they said. A `/2` arm states
    /// both, and an arm that omits its rule is refused by name. Promoting a file from one to the other
    /// is an edit, and an edit changes the file's digest, so a pre-registration cannot acquire an axis
    /// afterwards without that being visible in every document that cites it.
    pub const SCHEMA_V2: &'static str = "aporia.protocol/2";

    /// A protocol whose arms state a resolution rule beside their mask and trust rule, and whose
    /// `entries` section names a control set.
    ///
    /// `/2` taught this by absence: it froze a control-cleanliness metric and then measured eight
    /// entries, none of which was marked control, so the quantity had no rows and could only be
    /// reported as unmeasurable. A `/3` file cannot be written in that shape — `entries.control` is
    /// required and non-empty — and an arm that does not say which scale rule it certifies under is
    /// refused, for the same reason an arm that did not say which channels it was blind to was refused.
    pub const SCHEMA_V3: &'static str = "aporia.protocol/3";

    /// A protocol that freezes its own pilot: the reduced scope the infrastructure check is permitted
    /// to run, written into the pre-registration rather than left to a command line.
    ///
    /// `/3` learned this the expensive way. Its stopping rule said the pilot was "one entry, two seeds
    /// and the two smallest budgets", and its runner refuses every flag that shapes what is measured
    /// beside `--plan` — so the pilot had no way to be smaller than the experiment, ran the full plan,
    /// and the deviation was recorded in the analysis as a defect of the freeze rather than of the run.
    /// A `/4` file states the scope, and `--pilot` reads it from the file: the only freedom a pilot
    /// gets is to be smaller, and it is bounded by what this schema has already frozen.
    pub const SCHEMA_V4: &'static str = "aporia.protocol/4";

    /// The schemas this reader accepts, in the order a refusal names them.
    pub const SCHEMAS: [&'static str; 4] = [
        Self::SCHEMA,
        Self::SCHEMA_V2,
        Self::SCHEMA_V3,
        Self::SCHEMA_V4,
    ];

    /// Read a protocol from a file, naming the path in every refusal.
    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let value =
            aporia_store::Json::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        let digest = aporia_store::digest::sha256_hex(text.as_bytes())[..16].to_string();
        Self::from_json(&value)
            .map(|protocol| Protocol {
                digest: Some(digest),
                ..protocol
            })
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    #[must_use]
    pub fn arm_names(&self) -> Vec<&str> {
        self.arms.iter().map(|a| a.name.as_str()).collect()
    }

    /// The plan for one named arm. An arm is chosen by name and never defaulted: a run that silently
    /// used the full instrument when the protocol lists seven arms is the defect this refuses.
    pub fn arm(&self, name: &str) -> Result<(Plan, Frozen), String> {
        let arm = self.arms.iter().find(|a| a.name == name).ok_or_else(|| {
            format!(
                "protocol {:?} has no arm {name:?}; it has {}",
                self.id,
                self.arm_names().join(", ")
            )
        })?;
        let mut plan = self.plan.clone();
        plan.ablate.clone_from(&arm.ablate);
        // The second axis an arm may move, set in the same place and for the same reason as the first.
        plan.trust = arm.trust;
        // The third, and the one E1.4 varies: the bar itself stays the plan's, so four arms certify
        // against one scale and a difference between them cannot be a difference in what "coarse" means.
        plan.resolution = arm.resolution;
        // The fourth axis an arm may move, with both bars still the plan's: the arms hold themselves to
        // one scale and one density, so a difference between them cannot be a difference in what the
        // bar was.
        plan.certify = arm.certify;
        Ok((
            plan,
            Frozen {
                id: self.id.clone(),
                arm: arm.name.clone(),
                question: self.question.clone(),
                protocol_digest: self.digest.clone(),
                pilot: false,
            },
        ))
    }

    /// The same arm at the scope this file froze for its pilot.
    ///
    /// A method on the protocol rather than arithmetic in the CLI, because "smaller, and only in the
    /// four dimensions the freeze already declared" is part of what the pre-registration means and has
    /// to be checkable without running something. Returns the reduced plan and the entry list to run,
    /// with [`Frozen::pilot`] set so the document says what it is.
    pub fn pilot(&self, arm_name: &str) -> Result<(Plan, Vec<String>, Frozen), String> {
        let pilot = self.pilot.as_ref().ok_or_else(|| {
            format!(
                "protocol {:?} freezes no pilot scope, so there is nothing for --pilot to run",
                self.id
            )
        })?;
        let (mut plan, mut frozen) = self.arm(arm_name)?;
        if !pilot.arms.iter().any(|name| name == arm_name) {
            return Err(format!(
                "protocol {:?} does not include arm {arm_name:?} in its pilot, which names {}",
                self.id,
                pilot.arms.join(", ")
            ));
        }
        plan.budgets.clone_from(&pilot.budgets);
        plan.seeds.clone_from(&pilot.seeds);
        frozen.pilot = true;
        Ok((plan, pilot.entries.clone(), frozen))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "a pre-registration is one object read in one place: the schema gate, the plan \
                  section, the arms with their two axes, the entry lists and the deciding metric have \
                  to be checked against each other here, because a refusal that lives in another \
                  function is a rule a later edit can drop without noticing"
    )]
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let schema = value
            .get("schema")
            .and_then(Json::as_str)
            .unwrap_or("<missing>");
        if !Self::SCHEMAS.contains(&schema) {
            return Err(format!(
                "unrecognised protocol schema {schema:?}; this tool reads {}",
                Self::SCHEMAS.join(" and ")
            ));
        }
        let v2 = schema == Self::SCHEMA_V2;
        let v3 = schema == Self::SCHEMA_V3;
        let v4 = schema == Self::SCHEMA_V4;
        // The two schemas whose arms each state their own trust rule. `/3` and `/4` inherit the
        // obligation rather than relaxing it: a file that adds an axis is not allowed to forget one.
        let rules_per_arm = v2 || v3 || v4;
        // The scale axis and the control set are obliged of every schema from `/3` up, so `/4` reads
        // them through the same checks rather than through a second copy that could drift.
        let scale_rules = v3 || v4;
        let text = |key: &str| -> Result<String, String> {
            value
                .get(key)
                .and_then(Json::as_str)
                .map(str::to_string)
                .ok_or_else(|| format!("protocol: {key} is missing"))
        };
        let plan_value = value
            .get("plan")
            .ok_or_else(|| "protocol: plan is missing".to_string())?;
        if plan_value.get("ablate").is_some() {
            return Err(
                "protocol: the plan section does not carry ablate — each arm states its own mask"
                    .to_string(),
            );
        }
        if rules_per_arm && plan_value.get("trust").is_some() {
            return Err(format!(
                "protocol: a {} plan section does not carry trust — each arm states its own trust \
                 rule, beside its mask",
                Self::SCHEMA_V2
            ));
        }
        if scale_rules && plan_value.get("resolution").is_some() {
            return Err(format!(
                "protocol: a {} plan section does not carry resolution — each arm states its own \
                 scale rule, beside its mask and its trust rule",
                Self::SCHEMA_V3
            ));
        }
        if v4 && plan_value.get("certify").is_some() {
            return Err(format!(
                "protocol: a {} plan section does not carry certify — each arm states its own adequacy criterion, beside its mask, its trust rule and its scale rule",
                Self::SCHEMA_V4
            ));
        }
        if v4 && plan_value.get("certify_density").is_none() {
            return Err(format!(
                "protocol: a {} plan must state certify_density, because the density its arms hold themselves to is one number for the whole experiment, and a bar that travelled nowhere could be moved after the run without any document noticing",
                Self::SCHEMA_V4
            ));
        }
        if scale_rules && plan_value.get("certify_share").is_none() {
            // The bar is the single number the scale rules act on, and every arm shares it on purpose:
            // an experiment whose arms each chose a resolution would be several experiments. So the
            // plan states it once, and a file that left it to this reader's default is refused rather
            // than measured against a scale nobody froze.
            return Err(format!(
                "protocol: a {} plan must state certify_share, because the scale its arms hold \
                 themselves to is part of what the file measures",
                Self::SCHEMA_V3
            ));
        }
        // `Plan::from_json` requires every field it reads, including the mask, because a results
        // document that lost its `ablate` would otherwise be read as the full instrument. A protocol
        // states no mask in its plan on purpose, so the empty mask is written in here rather than
        // being allowed to become a default inside the plan reader.
        //
        // The trust rule needs no such injection: a plan section that names none *is* `current`, and
        // not as a silent default — see [`Plan::from_json`] for why that one field is read from a
        // document's history rather than required of it.
        let Json::Obj(plan_fields) = plan_value else {
            return Err("protocol: plan must be an object".to_string());
        };
        let mut with_mask = plan_fields.clone();
        with_mask.push(("ablate".to_string(), Json::Arr(Vec::new())));
        let plan = Plan::from_json(&Json::Obj(with_mask))?;
        let arms_value = value
            .get("arms")
            .and_then(Json::as_array)
            .ok_or_else(|| "protocol: arms is missing or is not a list".to_string())?;
        if arms_value.is_empty() {
            return Err("protocol: arms is empty, so there is nothing to compare".to_string());
        }
        let mut arms = Vec::new();
        for item in arms_value {
            let name = item
                .get("name")
                .and_then(Json::as_str)
                .ok_or_else(|| "protocol: an arm has no name".to_string())?
                .to_string();
            if arms.iter().any(|a: &ProtocolArm| a.name == name) {
                return Err(format!("protocol: arm {name:?} is named twice"));
            }
            let masks = item
                .get("ablate")
                .and_then(Json::as_array)
                .ok_or_else(|| format!("protocol: arm {name:?} has no ablate list"))?;
            let silenced: Vec<String> = masks
                .iter()
                .map(|mask| mask.as_str().unwrap_or_default().to_string())
                .collect();
            let ablate = plan_channels(&silenced, &format!("protocol: arm {name:?}"))?;
            // The arm's trust rule, required in one schema version and refused in the other. Both
            // refusals are about the same thing: a file that does not say which rule its arms ran
            // under cannot be the record of what it measured, and a file that says it in a place the
            // schema does not define would be read differently by two builds.
            let trust = match item.get("trust") {
                Some(_) if !rules_per_arm => {
                    return Err(format!(
                        "protocol: arm {name:?} states a trust variant, and {schema} arms state a \
                         mask only. Promote the file to {} in the commit that means to change what \
                         it measures.",
                        Self::SCHEMA_V2
                    ));
                }
                Some(value) => {
                    let text = value.as_str().ok_or_else(|| {
                        format!("protocol: arm {name:?} has a trust variant that is not a name")
                    })?;
                    Trust::parse(text).ok_or_else(|| {
                        format!(
                            "protocol: arm {name:?} names the unknown trust variant {text:?}; this \
                             tool knows {}",
                            Trust::names().join(", ")
                        )
                    })?
                }
                None if rules_per_arm => {
                    return Err(format!(
                        "protocol: arm {name:?} states no trust variant, and a {schema} arm is its \
                         mask and its rule together",
                    ));
                }
                None => Trust::Current,
            };
            // The scale axis: obliged of a `/3` arm, refused on an earlier one, exactly as the trust
            // rule above is. A file that could state a resolution rule in its plan or its arm would be
            // read two ways by two builds, which is the reason these refusals are per schema rather
            // than per field.
            let resolution = match item.get("resolution") {
                Some(_) if !scale_rules => {
                    return Err(format!(
                        "protocol: arm {name:?} states a resolution rule, and {schema} arms state a \
                         mask{} only. Promote the file to {} in the commit that means to change what \
                         it measures.",
                        if v2 { " and its trust rule" } else { "" },
                        Self::SCHEMA_V3
                    ));
                }
                Some(value) => {
                    let text = value.as_str().ok_or_else(|| {
                        format!("protocol: arm {name:?} has a resolution rule that is not a name")
                    })?;
                    aporia_boundary::Resolution::parse(text).ok_or_else(|| {
                        format!(
                            "protocol: arm {name:?} names the unknown resolution variant {text:?}; \
                             this tool knows {}",
                            aporia_boundary::Resolution::names().join(", ")
                        )
                    })?
                }
                None if scale_rules => {
                    return Err(format!(
                        "protocol: arm {name:?} states no resolution rule, and a {} arm is its mask, \
                         its trust rule and its scale rule together",
                        Self::SCHEMA_V3
                    ));
                }
                None => aporia_boundary::Resolution::Current,
            };
            // The criterion axis: obliged of a `/4` arm and refused on an earlier one, exactly as the
            // scale rule above it is, because an arm that did not say what it measured adequacy
            // against would be a different experiment wearing the same name.
            let certify = match item.get("certify") {
                Some(_) if !v4 => {
                    return Err(format!(
                        "protocol: arm {name:?} states a certify criterion, and {schema} arms state a mask, a trust rule and a scale rule. Promote the file to {} in the commit that means to change what it measures.",
                        Self::SCHEMA_V4
                    ));
                }
                Some(value) => {
                    let text = value.as_str().ok_or_else(|| {
                        format!("protocol: arm {name:?} has a certify criterion that is not a name")
                    })?;
                    aporia_boundary::Certify::parse(text).ok_or_else(|| {
                        format!(
 "protocol: arm {name:?} names the unknown certify criterion {text:?}; this tool knows {}",
                            aporia_boundary::Certify::names().join(", ")
                        )
                    })?
                }
                None if v4 => {
                    return Err(format!(
                        "protocol: arm {name:?} states no certify criterion, and a {} arm is its mask, its trust rule, its scale rule and its adequacy criterion together",
                        Self::SCHEMA_V4
                    ));
                }
                None => aporia_boundary::Certify::Size,
            };
            arms.push(ProtocolArm {
                name,
                ablate,
                trust,
                resolution,
                certify,
            });
        }
        // Two arms the instrument cannot tell apart are one measurement under two names, and a
        // comparison that reports both would count one experiment twice. Under `/1` the masks alone
        // decided an arm and this reduced to the existing name-uniqueness rule; under `/2` the two
        // axes are one definition, so they are checked together.
        for (at, arm) in arms.iter().enumerate() {
            for other in arms.iter().skip(at + 1) {
                let same_mask = arm.ablate.len() == other.ablate.len()
                    && arm.ablate.iter().all(|c| other.ablate.contains(c));
                if same_mask
                    && arm.trust == other.trust
                    && arm.resolution == other.resolution
                    && arm.certify == other.certify
                {
                    return Err(format!(
                        "protocol: arms {:?} and {:?} state the same ablate mask, the same trust rule and the same \
                         resolution rule, so they are one measurement under two \
                         names",
                        arm.name, other.name
                    ));
                }
                // A `/3` file that differs only in its bar is a different matter, and is refused by the
                // plan check above rather than here: under this schema the bar is not an arm's to move.
            }
        }
        let string_list = |key: &str| -> Result<Vec<String>, String> {
            let items = value
                .get("entries")
                .and_then(|e| e.get(key))
                .and_then(Json::as_array)
                .ok_or_else(|| format!("protocol: entries.{key} is missing or is not a list"))?;
            let mut out = Vec::new();
            for item in items {
                let name = item
                    .as_str()
                    .ok_or_else(|| format!("protocol: entries.{key} holds a non-string"))?;
                if out.contains(&name.to_string()) {
                    return Err(format!("protocol: entries.{key} names {name:?} twice"));
                }
                out.push(name.to_string());
            }
            Ok(out)
        };
        let names = string_list("run")?;
        if names.is_empty() {
            return Err("protocol: entries.run is empty".to_string());
        }
        // A schema-2 experiment is defined by which rows can decide it, so the file has to say which
        // entries it means by the resolvable set rather than leaving that to prose beside the numbers.
        // The two lists must cover `run` exactly: an entry in neither is a row whose universe would be
        // chosen by whoever read the file afterwards.
        let (resolvable, sub_granular, control) = if rules_per_arm {
            let resolvable = string_list("resolvable")?;
            let sub_granular = string_list("sub_granular")?;
            // The control set is obliged of a `/3` file and absent under `/2`, whose committed freeze
            // could not acquire one without an edit after its own run.
            let control = if scale_rules {
                string_list("control")?
            } else {
                Vec::new()
            };
            if resolvable.is_empty() {
                return Err(
                    "protocol: entries.resolvable names no entry, so the deciding set of this \
                     experiment is empty before it is measured"
                        .to_string(),
                );
            }
            if control.is_empty() && scale_rules {
                return Err(format!(
                    "protocol: a {} file whose entries.control names no entry has no rows on which \
                     false suspicion or unnecessary uncertainty could be measured. E1.3b froze a \
                     control-cleanliness metric and then ran eight entries, none of them marked \
                     control, and could only report the quantity as unmeasurable.",
                    Self::SCHEMA_V3
                ));
            }
            for (first_name, first, second_name, second) in [
                (
                    "entries.resolvable",
                    &resolvable,
                    "entries.sub_granular",
                    &sub_granular,
                ),
                (
                    "entries.resolvable",
                    &resolvable,
                    "entries.control",
                    &control,
                ),
                (
                    "entries.sub_granular",
                    &sub_granular,
                    "entries.control",
                    &control,
                ),
            ] {
                let shared: Vec<&str> = first
                    .iter()
                    .filter(|name| second.contains(name))
                    .map(String::as_str)
                    .collect();
                if !shared.is_empty() {
                    // Named by section, because a reader fixing a freeze needs to know which of the
                    // three lists to edit and a message that says "two of the sets" makes them go and
                    // look at all of them.
                    return Err(format!(
                        "protocol: {first_name} and {second_name} both name {}; an entry cannot be \
                         in one set and in another beside it",
                        shared.join(", ")
                    ));
                }
            }
            let covered: Vec<&String> = resolvable
                .iter()
                .chain(sub_granular.iter())
                .chain(control.iter())
                .collect();
            if covered.len() != names.len() || !names.iter().all(|n| covered.contains(&n)) {
                return Err(format!(
                    "protocol: entries.resolvable, entries.sub_granular and entries.control must \
                     cover entries.run exactly: run holds {} entry/entries and the sets hold {}",
                    names.len(),
                    covered.len()
                ));
            }
            (resolvable, sub_granular, control)
        } else {
            (Vec::new(), Vec::new(), Vec::new())
        };
        // An experiment is only pre-registered if the thing that decides it is written down. A
        // protocol file without a primary metric is a plan, not a protocol, and the runner refuses it
        // rather than letting a measurement be produced whose decider would be chosen later.
        let metric = value
            .get("primary_metric")
            .ok_or_else(|| "protocol: primary_metric is missing".to_string())?;
        // What a file is obliged to state about its decider grows with the schema rather than moving
        // between them. `/1` and `/2` name a universe and a definition; `/3` states its denominator,
        // how rows aggregate into an arm figure and that comparisons are paired — because a quantity
        // like this one can be driven to zero by an arm that certifies nothing, and only a stated
        // denominator and aggregation tell a reader which of the two happened.
        let required: &[&str] = if scale_rules {
            &[
                "name",
                "definition",
                "denominator",
                "aggregation",
                "paired_comparison",
            ]
        } else {
            &["name", "universe", "definition"]
        };
        for key in required {
            if metric.get(key).and_then(Json::as_str).is_none() {
                return Err(format!("protocol: primary_metric.{key} is missing"));
            }
        }
        let rule = metric
            .get("decision_rule")
            .and_then(Json::as_array)
            .ok_or_else(|| "protocol: primary_metric.decision_rule is missing".to_string())?;
        if rule.is_empty() {
            return Err("protocol: primary_metric.decision_rule states no outcome".to_string());
        }
        // The pilot is either the frozen scope `--pilot` reads, or nothing. A `/3` file that grew one
        // would be a freeze edited after its own pilot ran, which is the class of change the digest is
        // here to make visible rather than silent, so the key is refused rather than ignored.
        let arm_names: Vec<String> = arms.iter().map(|arm| arm.name.clone()).collect();
        let pilot = match value.get("pilot") {
            None if v4 => {
                return Err(format!(
                    "protocol: a {schema} file states no pilot section, so the infrastructure check \
                     that must precede this experiment has no frozen scope to run inside and would \
                     have to be given one on a command line — which is how {}'s pilot came to run the \
                     full plan while its own stopping rule said it should not",
                    Self::SCHEMA_V3
                ));
            }
            None => None,
            Some(_) if !v4 => {
                return Err(format!(
                    "protocol: a `pilot` section belongs to {}, and {schema} files do not have one. \
                     Adding a scope to a freeze that already ran would be editing the pre-registration",
                    Self::SCHEMA_V4
                ));
            }
            Some(item) => {
                let list = |key: &str| -> Result<Vec<String>, String> {
                    let items = item.get(key).and_then(Json::as_array).ok_or_else(|| {
                        format!("protocol: pilot.{key} is missing or is not a list")
                    })?;
                    let mut out = Vec::new();
                    for entry in items {
                        let name = entry
                            .as_str()
                            .ok_or_else(|| format!("protocol: pilot.{key} holds a non-string"))?
                            .to_string();
                        if out.contains(&name) {
                            return Err(format!("protocol: pilot.{key} names {name:?} twice"));
                        }
                        out.push(name);
                    }
                    if out.is_empty() {
                        return Err(format!(
                            "protocol: pilot.{key} is empty, so the pilot would run nothing and \
                             prove nothing about the run it precedes"
                        ));
                    }
                    Ok(out)
                };
                let numbers = |key: &str, frozen: &[u64]| -> Result<Vec<u64>, String> {
                    let items = item.get(key).and_then(Json::as_array).ok_or_else(|| {
                        format!("protocol: pilot.{key} is missing or is not a list")
                    })?;
                    let mut out = Vec::new();
                    for entry in items {
                        let at = entry
                            .as_u64()
                            .ok_or_else(|| format!("protocol: pilot.{key} holds a non-number"))?;
                        if !frozen.contains(&at) {
                            return Err(format!(
                                "protocol: pilot.{key} names {at}, which this file's plan does not \
                                 measure — a pilot may be smaller than its experiment and nothing else"
                            ));
                        }
                        if out.contains(&at) {
                            return Err(format!(
                                "protocol: pilot.{key} names {at} twice, so the number of rows the \
                                 pilot charges itself would depend on how the list was typed"
                            ));
                        }
                        out.push(at);
                    }
                    if out.is_empty() {
                        return Err(format!("protocol: pilot.{key} is empty"));
                    }
                    Ok(out)
                };
                let arms = list("arms")?;
                for name in &arms {
                    if !arm_names.contains(name) {
                        return Err(format!(
                            "protocol: pilot arms names {name:?}, which is not one of this file's arms"
                        ));
                    }
                }
                let entries = list("entries")?;
                for name in &entries {
                    if !names.contains(name) {
                        return Err(format!(
                            "protocol: pilot entries names {name:?}, which is not in entries.run"
                        ));
                    }
                }
                let checks = list("checks")?;
                Some(Pilot {
                    arms,
                    entries,
                    budgets: numbers("budgets", &plan.budgets)?,
                    seeds: numbers("seeds", &plan.seeds)?,
                    checks,
                })
            }
        };
        Ok(Self {
            id: text("id")?,
            schema: schema.to_string(),
            question: text("question")?,
            plan,
            arms,
            entries: names,
            resolvable,
            sub_granular,
            control,
            pilot,
            digest: None,
        })
    }
}
