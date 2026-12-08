//! The results document and the identity a run's plan and corpus digest to.

use super::plan::Plan;
use super::protocol::Frozen;
use super::sweep::Sweep;
use crate::corpus::Entry;
use aporia_boundary::Trust;
use aporia_store::Environment;
use aporia_store::Json;

/// What a results document from this build means, and when that meaning changed.
///
/// Bumped when a field's *definition* changes, not when a field is added: `/2` splits a
/// counterexample's cost into oracle calls and model executions, because a row from `/1` counted only
/// calls and called them evaluations. Two documents that answer different questions must not share a
/// measurement identity, so the schema is part of the digest — see [`identity_of`].
pub const RESULTS_SCHEMA: &str = "aporia.results/2";

/// Everything a report needs, in one document, with the environment it was measured on.
#[must_use]
pub fn results_json(
    sweeps: &[Sweep],
    entries: &[Entry],
    plan: &Plan,
    environment: &Environment,
    frozen: Option<&Frozen>,
) -> Json {
    let plan_value = plan_json(plan);
    let entries_value = entries_json(entries);
    // A results document says which question its plan can answer, so an ablation arm carries H1's
    // question rather than the strategy question its single arm cannot address. A run that came from
    // a frozen protocol quotes that file instead, because a protocol's question is decided before the
    // arms exist — and an experiment about whether one channel's result transfers is neither of the
    // two questions a plan shape can infer. The question is not part of the identity; the plan is.
    let question = match frozen {
        Some(frozen) => frozen.question.as_str(),
        None if plan.ablate.is_empty() => {
            "can a computation-aware multi-evidence search discover and localise regions of distrust \
             using fewer evaluations than simpler exploration strategies"
        }
        None => {
            "does the five-channel evidence model localise regions that no strict subset of the \
             channels localises at the same charged cost"
        }
    };
    let mut fields = vec![
        ("schema", Json::text(RESULTS_SCHEMA)),
        ("identity", Json::text(run_identity(plan, entries))),
        (
            "protocol",
            frozen.map_or(Json::Null, |frozen| {
                Json::object(vec![
                    ("id", Json::text(frozen.id.clone())),
                    ("arm", Json::text(frozen.arm.clone())),
                    (
                        "digest",
                        frozen
                            .protocol_digest
                            .as_ref()
                            .map_or(Json::Null, |d| Json::text(d.clone())),
                    ),
                ])
            }),
        ),
        ("question", Json::text(question)),
        // Which trust rule labelled these rows, named in every document whether or not the plan
        // section had to carry it. This is provenance beside the identity rather than part of it: a
        // reader opening a `Current` run has to be able to see that it says `current`, and a reader
        // comparing two documents must not have to infer the rule from which optional field is
        // present. The machine that enforces "different rule, different measurement" is the digest,
        // and [`plan_json`] carries it.
        ("trust", Json::text(plan.trust.name())),
        // The scale axis, in every document for the same reason and with the same status: the identity
        // carries it only when it moved, and a reader comparing two documents should not have to work
        // out which optional field is the absent one. The bar travels with the rule because a rule
        // without the scale it acted on is a word, not a measurement.
        ("resolution", Json::text(plan.resolution.name())),
        ("certify_share", Json::number(plan.certify_share)),
        // The criterion and its density bar, in every document beside the scale bar. E1.5's arms differ
        // by exactly this field, and a header that states which scale was withheld at but not *what
        // withholding was measured against* leaves a reader to infer the criterion from which optional
        // part of the plan section is present — the inference `plan_json` deliberately avoids by
        // carrying the bars beside the rule that reads them.
        ("certify", Json::text(plan.certify.name())),
        ("certify_density", Json::number(plan.certify_density)),
        ("plan", plan_value),
        ("entries", entries_value),
        // Could the atlas have enclosed what each entry declares, at the granularity this policy
        // permits? Computed here, at load time and from the atlas's own partition rule, because 0038's
        // account of E1.3's failed condition turned on a limit that was only visible after the run:
        // a region thinner than any leaf the depth cap allows cannot be localised by any trust rule,
        // and a reader of these rows is entitled to know which ones that was before scoring them.
        //
        // Outside the identity, for the reason the paragraph above gives for `trust` in reverse: this
        // says nothing about what was measured, only about what could be, and folding it into the
        // hashed sections would have renamed every committed measurement the moment the check existed.
        // It travels with each entry's `truth_digest`, so an edited declaration shows up as a different
        // record rather than as an old class beside a new claim.
        (
            "reachability",
            crate::reach::section(entries, &plan.trust.policy()),
        ),
        ("environment", environment_json(environment)),
        (
            "sweeps",
            Json::Arr(sweeps.iter().map(Sweep::to_json).collect()),
        ),
        // Which entries the plan covered and could not be measured, with the reason the loader gave.
        // A silently skipped entry is a number that went missing from a comparison without anyone
        // noticing — the reason the corpus loader already refuses a directory the registry names and
        // the filesystem lacks. E13's metric is that a refusal is *reported*, so the refusal belongs
        // in the document rather than in nobody's.
        (
            "refused",
            Json::Arr(
                entries
                    .iter()
                    .filter_map(|e| {
                        crate::corpus::unmeasurable(e).map(|reason| {
                            Json::object(vec![
                                ("entry", Json::text(e.id())),
                                ("reason", Json::text(reason)),
                            ])
                        })
                    })
                    .collect(),
            ),
        ),
        (
            "comparison",
            Json::Arr(crate::metrics::compare(
                &sweeps
                    .iter()
                    .flat_map(|s| s.outcomes.clone())
                    .collect::<Vec<_>>(),
            )),
        ),
    ];
    // Written only for a pilot run, so the bytes of every full measurement are exactly what they were
    // before the option existed — and a reader who opens a document about the plumbing can tell that
    // from a document about the experiment without knowing how it was invoked.
    if frozen.is_some_and(|frozen| frozen.pilot) {
        fields.push(("pilot", Json::Bool(true)));
    }
    Json::object(fields)
}

/// What the run was asked to do, as the document records it. Its own function because the identity of
/// a measurement is a digest of exactly this, and two definitions of "the plan" must not be able to
/// drift apart.
///
/// The trust variant is written **only** when it is not [`Trust::Current`], and that omission is a
/// measured decision rather than a shortcut. The identity of a measurement is a digest of this object,
/// and every committed file in `benchmarks/results/` was labelled under `Current`, so writing the field
/// unconditionally would have renamed 330 published rows the moment the instrument learned to name a
/// rule it had not changed — and a rerun of a frozen protocol could then no longer be recognised as the
/// measurement it reproduces. A run under any other variant *does* write it, so a variant row cannot
/// overwrite the row measured under another rule, which is the other half of the requirement. The name
/// is also recorded unconditionally at the top level of every results document, where it is visible to
/// a reader and outside the digest: see [`results_json`].
/// measurement identity. A test of the compatibility rule below has to be able to ask what this
/// function writes for a plan that names no variant, and a reader of a published file can recompute
/// its own identity from it, so it is the module's public shape rather than a private detail.
#[must_use]
pub fn plan_json(plan: &Plan) -> Json {
    let mut fields: Vec<(String, Json)> = vec![
        (
            "budgets".to_string(),
            Json::Arr(plan.budgets.iter().map(|b| Json::count(*b)).collect()),
        ),
        (
            "strategies".to_string(),
            Json::Arr(
                plan.strategies
                    .iter()
                    .map(|s| Json::text(s.name()))
                    .collect(),
            ),
        ),
        (
            "seeds".to_string(),
            Json::Arr(plan.seeds.iter().map(|s| Json::count(*s)).collect()),
        ),
        ("grid_per_axis".to_string(), Json::count(plan.grid as u64)),
        (
            "minimise_budget".to_string(),
            Json::count(plan.minimise_budget),
        ),
        // Which channels this arm was blind to, by name. In the identity, so an ablation arm cannot
        // overwrite the arm it is measured against; in the file, so a reader can tell an arm that
        // lacked a channel from one whose channel found nothing.
        (
            "ablate".to_string(),
            Json::Arr(
                plan.ablate
                    .iter()
                    .map(|c| Json::text(c.name()))
                    .collect::<Vec<_>>(),
            ),
        ),
        // The rates that cost evaluations are part of the definition of the measurement, so
        // they travel with its results: without them a reader cannot tell a channel that
        // changed nothing from a channel that was never sampled.
        ("probe_every".to_string(), Json::count(plan.probe_every)),
        (
            "numerical_every".to_string(),
            Json::count(plan.numerical_every),
        ),
        (
            "differential_every".to_string(),
            Json::count(plan.differential_every),
        ),
        (
            "symmetric_every".to_string(),
            Json::count(plan.symmetric_every),
        ),
        ("refine_every".to_string(), Json::count(plan.refine_every)),
        (
            "calibrate_every".to_string(),
            Json::count(plan.calibrate_every),
        ),
    ];
    if plan.trust != Trust::Current {
        // Beside `ablate`, because that is what it is: a second declared axis of the comparison
        // rather than a rate that happens to differ.
        let at = fields
            .iter()
            .position(|(name, _)| name == "ablate")
            .map_or(fields.len(), |at| at + 1);
        fields.insert(at, ("trust".to_string(), Json::text(plan.trust.name())));
    }
    if plan.resolution != aporia_boundary::Resolution::Current {
        // The third declared axis, beside the other two and under the same discipline: written only
        // when it is not the default, so a default plan still serialises to the bytes that named the
        // committed measurements, and written *with its bar*, because a plan that said it demanded a
        // resolution and not which one could be re-run against a different scale without moving its
        // identity. That is the one thing an axis carried in the plan exists to prevent.
        let at = fields
            .iter()
            .position(|(name, _)| name == "ablate")
            .map_or(fields.len(), |at| at + 1);
        fields.insert(
            at,
            ("resolution".to_string(), Json::text(plan.resolution.name())),
        );
        fields.insert(
            at + 1,
            (
                "certify_share".to_string(),
                Json::number(plan.certify_share),
            ),
        );
        // The criterion and its bar travel with the rule that reads them, for the same reason the
        // share does — and only where a rule reads them. A `size` plan never asks how many
        // evaluations a leaf holds, so writing its density bar would rename measurements that the
        // bar cannot have influenced: the reproduction gate caught exactly that, with E1.4's three
        // withholding arms coming back under a different identity than the ones they published.
        // Under `Resolution::Current` nothing is written for them either, because a criterion that
        // acts on no label is not a different measurement: two plans that differ only there must
        // digest alike, or the runner would refuse the second as a duplicate of a measurement that
        // is in fact identical to it.
        if plan.certify != aporia_boundary::Certify::Size {
            fields.insert(
                at + 2,
                ("certify".to_string(), Json::text(plan.certify.name())),
            );
            fields.insert(
                at + 3,
                (
                    "certify_density".to_string(),
                    Json::number(plan.certify_density),
                ),
            );
        }
    }
    Json::Obj(fields)
}

/// Which corpus entries were covered, and what each one claimed. The claim travels with the name —
/// and with the digest of the file it was read from — because measuring against an edited
/// `truth.json` is a different measurement. Before the digest, editing a region's numbers left the
/// identity untouched, so the corrected run could overwrite the published one's name.
/// The identity a results document carries for this plan and this entry list: the digest of the two
/// sections that decide what was measured.
///
/// One definition, because three things have to agree on it — the document's `identity` field, the
/// filename the writer refuses to overwrite, and the manifest each archive records so that a directory
/// can be recognised without its document. A second spelling is where those three would drift.
#[must_use]
pub fn run_identity(plan: &Plan, entries: &[Entry]) -> String {
    identity_of(RESULTS_SCHEMA, &plan_json(plan), &entries_json(entries))
}

fn entries_json(entries: &[Entry]) -> Json {
    Json::Arr(
        entries
            .iter()
            .map(|e| {
                Json::object(vec![
                    ("entry", Json::text(e.id())),
                    ("fault", Json::text(e.truth.fault.clone())),
                    ("method", Json::text(e.truth.method.clone())),
                    ("control", Json::Bool(e.truth.control)),
                    (
                        "declared_regions",
                        Json::count(e.truth.regions.len() as u64),
                    ),
                    // The claim itself, not just its shape. An edit to a region's numbers changes
                    // this, and therefore changes the measurement's name.
                    ("truth_digest", Json::text(e.truth_digest.clone())),
                ])
            })
            .collect(),
    )
}

/// The identity of one measurement: a short digest of what its fields mean, the plan it ran, and the
/// entries it covered.
///
/// This exists because a measurement needs an address. Under the old name -- the second the run
/// finished -- two runs of one plan were two unnameable experiments, and "is this the same measurement
/// I published last month, or a different one?" had no answer that did not involve reading both files
/// and diffing them by hand. Derived from the document's own `schema`, `plan` and `entries` sections,
/// so the bytes of a results file decide its name and a reader can recompute it.
///
/// The schema is in the digest for the same reason the sampling rates are: a run whose cost column
/// counts a different quantity is a different experiment, even when its plan and its corpus are
/// byte-identical. Without it, re-measuring after a definition change would either collide with the
/// published file's name or need a hand-written second name.
///
/// Two things are deliberately *not* in it. The clock, because when a machine ran is not part of the
/// question being asked. And the environment, because the same experiment run on another OS, or read
/// from another corpus directory, is the same experiment -- `environment` still travels in the
/// document as provenance for the numbers; it just does not name them.
///
/// List-valued plan fields and the entry list are sorted before digesting: `--strategies adaptive,random`
/// and `--strategies random,adaptive` measure one comparison, so the name must not depend on the order
/// the flags were typed in.
#[must_use]
pub fn identity_of(schema: &str, plan: &Json, entries: &Json) -> String {
    let mut key = String::new();
    key.push_str("schema=");
    key.push_str(schema);
    key.push('\n');
    if let Json::Obj(fields) = plan {
        for (name, value) in fields {
            let text = match value {
                Json::Arr(items) => {
                    let mut parts: Vec<String> = items.iter().map(Json::to_compact).collect();
                    parts.sort();
                    parts.join(",")
                }
                other => other.to_compact(),
            };
            key.push_str(name);
            key.push('=');
            key.push_str(&text);
            key.push('\n');
        }
    }
    let mut covered: Vec<String> = match entries {
        Json::Arr(items) => items.iter().map(Json::to_compact).collect(),
        _ => Vec::new(),
    };
    covered.sort();
    key.push_str("entries=");
    key.push_str(&covered.join(","));
    // A prefix, not the whole digest: this is a name a human types and greps, not a checksum of the
    // file's bytes. 48 bits is far past the number of measurements this corpus will ever record.
    aporia_store::digest::sha256_hex(key.as_bytes())[..12].to_string()
}

/// The identity a results document carries: the recorded one when the writer computed it, and the one
/// the document's own schema, plan and entries imply when it predates the field. Both paths read the
/// file, so a published measurement can be named without knowing what build wrote it.
#[must_use]
pub fn results_identity(results: &Json) -> Option<String> {
    if let Some(recorded) = results.get("identity").and_then(Json::as_str) {
        return Some(recorded.to_string());
    }
    let schema = results.get("schema").and_then(Json::as_str)?;
    let plan = results.get("plan")?;
    let entries = results.get("entries")?;
    Some(identity_of(schema, plan, entries))
}

fn environment_json(environment: &Environment) -> Json {
    Json::object(vec![
        ("os", Json::text(environment.os.clone())),
        ("arch", Json::text(environment.arch.clone())),
        (
            "cpu_features",
            Json::Arr(
                environment
                    .cpu_features
                    .iter()
                    .map(|f| Json::text(f.clone()))
                    .collect(),
            ),
        ),
        ("rust_channel", Json::text(environment.rust_channel.clone())),
        (
            "notes",
            Json::object(
                environment
                    .notes
                    .iter()
                    .map(|(k, v)| (k.as_str(), Json::text(v.clone())))
                    .collect(),
            ),
        ),
    ])
}
