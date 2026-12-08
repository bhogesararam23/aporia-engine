//! Archives: their names, and running one back through replay.

use super::plan::Plan;
use crate::corpus::Entry;
use aporia_boundary::Trust;
use aporia_search::Strategy;

/// The directory one campaign's archive is written to, naming every axis a measurement can vary on.
///
/// Every one of them has to appear, because two arms that share a directory is one arm silently
/// replacing the other's evidence, and the point of keeping archives is that a reported number can be
/// opened later. Named per entry, not per family, for that reason: two entries in one family otherwise
/// overwrite each other. The ablation suffix exists because E2's eleven arms share entry, strategy and
/// seed. The trust suffix exists because E1.3b's arms share the entry, the seed, the budget, the
/// strategy and the mask, and differ only in the rule that decided what they were allowed to call
/// trusted. Both suffixes use canonical order — the enum's, not the caller's — so
/// `--ablate physical,behavioral` and `--ablate behavioral,physical` are one arm with one directory.
///
/// `Trust::Current` takes no suffix, which is the same compatibility decision as
/// [`plan_json`]'s omitted field and stated here rather than there because the two must not be able to
/// disagree: an archive written before variants existed already records its rule inside its own
/// manifest, and renaming its directory would make a committed archive unreachable by path.
#[must_use]
pub fn archive_name(entry: &Entry, plan: &Plan, strategy: Strategy, seed: u64) -> String {
    let silenced: Vec<&str> = aporia_evidence::Channel::ALL
        .iter()
        .filter(|c| plan.ablate.contains(c))
        .map(|c| c.name())
        .collect();
    let arm = if silenced.is_empty() {
        String::new()
    } else {
        format!("-ablated-{}", silenced.join("+"))
    };
    let trust = if plan.trust == Trust::Current {
        String::new()
    } else {
        format!("-trust-{}", plan.trust.name())
    };
    // The third axis an arm can move, named the same way and for the same reason: two arms that share
    // an entry, a seed and a mask but disagree about whether a coarse quiet leaf may be certified write
    // archives that are not the same measurement, and an archive is the bytes a reported number is
    // later opened from. A bar that differs between two arms of the same name is caught beside this, in
    // the manifest's recorded configuration, which the pre-run namespace guard compares.
    // The criterion enters the directory name beside the rule that reads it, so an arm that withheld
    // on evidence density cannot land in the directory of the arm that withheld on scale even when the
    // two partitions happen to agree.
    let certify = if plan.certify == aporia_boundary::Certify::Size
        || plan.resolution == aporia_boundary::Resolution::Current
    {
        String::new()
    } else {
        format!("-certify-{}", plan.certify.name())
    };
    let resolution = if plan.resolution == aporia_boundary::Resolution::Current {
        String::new()
    } else {
        format!("-res-{}", plan.resolution.name())
    };
    format!(
        "{}-{}-{}-seed{seed}{arm}{trust}{resolution}{certify}",
        entry.family,
        entry.name,
        strategy.name()
    )
}

/// Write the archive for one campaign and replay it, returning `(reproduced, matched, total)`.
///
/// This is where the store earns its place in the measurement: a finding is only reproducible if
/// re-running the archive's own A-IR over its own recorded inputs gives the same bits, so the
/// benchmark reports the replay result beside its detection numbers instead of assuming it.
///
/// `engine` is the sweep's own execution path, handed to the minimiser that decides each finding's
/// `case` field. Replay is deliberately *not* threaded through it: replay re-executes the archived
/// A-IR, which is the point of the check — see `aporia_store::replay`, and the archived-program case
/// that reports itself as not replayed rather than pretending.
pub fn archive_and_replay(
    entry: &Entry,
    campaign: &aporia_search::Campaign,
    plan: &Plan,
    strategy: Strategy,
    seed: u64,
    dir: &std::path::Path,
    engine: &mut dyn aporia_runtime::Executor,
) -> Result<(bool, u64, u64), String> {
    use aporia_store::{Environment, Json, Store};

    let model = entry.model.as_ref().ok_or("entry has no compiled model")?;
    let air = aporia_ir::to_text(model);
    // The campaign owns the mapping from a finding to its stored record; the only thing this harness
    // decides for itself is `case`, and it decides it by running the minimiser and keeping the
    // description only when the reduced case still violates the model.
    let findings = campaign.stored_findings(|f| {
        let minimal = aporia_minimize::minimize(
            &aporia_minimize::FailureOracle::new(model),
            engine,
            model,
            &f.representative,
            aporia_minimize::Config {
                budget: plan.minimise_budget,
                ..aporia_minimize::Config::default()
            },
        );
        minimal.verified.then(|| minimal.case.describe())
    });
    let decisions: Vec<Json> = campaign
        .decisions
        .iter()
        .map(|d| {
            Json::object(vec![
                ("evaluation", Json::count(d.evaluation)),
                ("family", Json::text(format!("{:?}", d.family))),
                ("cell", Json::count(u64::from(d.cell))),
                ("risk", Json::number(d.risk)),
                ("gain", Json::number(d.gain)),
                (
                    "x",
                    Json::Arr(d.x.iter().map(|v| Json::number(*v)).collect()),
                ),
            ])
        })
        .collect();
    let bands = campaign.atlas.bands();
    let mut environment = Environment::current()
        .with_toolchain()
        .with_source_version();
    environment
        .notes
        .push(("strategy".to_string(), strategy.name().to_string()));
    environment
        .notes
        .push(("seed".to_string(), seed.to_string()));
    environment.notes.push(("entry".to_string(), entry.id()));
    // Which measurement these bytes belong to, stated in the archive itself. The protocol fields are
    // written only when the run came from a frozen file; the identity is written whenever the caller
    // knew it, because the guard that keeps one experiment from replacing another is exact only when it
    // has something exact to compare. An archive written by a caller that did not know its identity is
    // what the guard's "predates" refusal reads, and it is named rather than guessed at.
    if let Some(identity) = plan.provenance.measurement_identity.as_deref() {
        environment
            .notes
            .push(("measurement_identity".to_string(), identity.to_string()));
    }
    if let Some(protocol) = plan.provenance.protocol.as_deref() {
        environment
            .notes
            .push(("protocol".to_string(), protocol.to_string()));
    }
    if let Some(arm) = plan.provenance.arm.as_deref() {
        environment.notes.push(("arm".to_string(), arm.to_string()));
    }
    if let Some(digest) = plan.provenance.protocol_digest.as_deref() {
        environment
            .notes
            .push(("protocol_digest".to_string(), digest.to_string()));
    }
    if plan.provenance.pilot {
        // An archive of a pilot is evidence about the plumbing, and the note is what says so in the
        // bytes rather than only in the directory somebody chose to pass.
        environment
            .notes
            .push(("pilot".to_string(), "true".to_string()));
    }
    let run = aporia_store::Run {
        model,
        model_text: &entry.source,
        air_text: &air,
        records: &campaign.records,
        config: campaign.config.json(),
        coverage: campaign.atlas.coverage(),
        atlas_csv: &campaign.atlas.to_csv(),
        bands: &bands,
        findings: &findings,
        decisions: &decisions,
        calibrator: &campaign.calibrator,
        correlation: &campaign.correlation,
        exec: aporia_runtime::ExecConfig {
            fp: aporia_runtime::FpMode::F64,
            // The guard the campaign actually ran under, not the type's default. `replay_loaded`
            // replays with this value, so archiving 50,000,000 for a run that was cut off at
            // 2,000,000 means the replay is allowed to finish where the experiment aborted -- and the
            // disagreement that follows would be reported as a reproduction failure of the build
            // rather than as the archive's own bookkeeping error.
            max_steps: campaign.config.max_steps_per_evaluation,
        },
        evaluations: campaign.evaluations,
        instruction_steps: campaign.instruction_steps,
        environment,
        created_unix_ms: 0,
    };
    let _ = std::fs::remove_dir_all(dir);
    let mut store = Store::create(dir).map_err(|e| e.to_string())?;
    store.write(&run).map_err(|e| e.to_string())?;
    let replay = aporia_store::replay_dir(dir).map_err(|e| e.to_string())?;
    Ok((replay.reproduced, replay.matched, replay.total))
}
