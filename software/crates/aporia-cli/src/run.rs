//! The commands that turn a model into a Trust Atlas, and one that turns an archive back into one.
//!
//! Two steps, kept apart on purpose. [`load_model`] (in `aporia-verdict`) turns a file into a verified A-IR model, and
//! [`run_and_report`] spends an evaluation budget on that model through whatever `Executor` the caller
//! brings and writes a report. An adapter that runs a foreign program replaces only the engine
//! argument — which is why nothing in `run_and_report` knows the word `.ap`, a path, or the DSL, and
//! why the scalar run and the `--program` run are one function with a different first argument.
//!
//! Nothing here analyses anything. The sampling, the five channels, the calibration, the fusion and
//! the atlas all live in the crates this crate calls; duplicating any of it would produce a second
//! answer to compare against the first.

use aporia_ir::Model;
use aporia_search::{Campaign, Config, run_with};
use aporia_store::label_text;
pub use aporia_verdict::model::{
    Exit, Loaded, can_be_sampled, compile_model, load_model, met_somewhere, nobody_meets,
};
use std::fmt::Write as _;
use std::io::Write;

/// True when the arguments ask what a command does rather than asking it to do something.
///
/// `--help` and `-h` count anywhere. The bare word `help` counts only as the *only* argument
/// (`aporia agent help`): anywhere else it is a value -- a project, a model file or an objective
/// that happens to be called `help` -- and reading it as a request for usage would print the text
/// and exit 0 without running what was asked, which in a CI job is a silent success.
#[must_use]
pub fn help_requested(flags: &[String]) -> bool {
    flags.iter().any(|arg| arg == "--help" || arg == "-h")
        || matches!(flags, [only] if only == "help")
}

/// Spend a budget on a model with an arbitrary execution path and write the same report.
///
/// The `execution` string is printed in the report because provenance is not decoration: a reader
/// looking at a Trust Atlas has to be able to tell whether APORIA did the arithmetic or asked
/// something else to do it. The campaign itself is the same code either way — that is the entire
/// point of the boundary, and the reason this function takes an `Executor` rather than a flag saying
/// "external".
pub fn run_and_report(
    loaded: &Loaded,
    config: Config,
    engine: &mut dyn aporia_runtime::Executor,
    execution: &str,
    archive: Option<&std::path::Path>,
    out: &mut impl Write,
) -> Exit {
    if let Err(message) = can_be_sampled(&loaded.model) {
        eprintln!("aporia: {message}");
        return Exit::Input;
    }
    let campaign = run_with(&loaded.model, config, engine);
    for notice in &loaded.notices {
        let _ = writeln!(out, "{notice}");
    }
    let _ = write!(out, "{}", report(&loaded.model, &campaign, execution));
    let verdict = if campaign.findings.is_empty() {
        Exit::Clean
    } else {
        Exit::Suspicious
    };
    let Some(dir) = archive else {
        return verdict;
    };
    match crate::archive::write(&loaded.model, &loaded.text, &campaign, execution, dir) {
        Ok(receipt) => {
            let _ = writeln!(
                out,
                "archive  {}  {} files, {} bytes  (manifest digests every one)",
                receipt.root.display(),
                receipt.files.len(),
                receipt.total_bytes()
            );
            verdict
        }
        Err(e) => {
            // The report above is still true. What is not true is that the artefact exists.
            eprintln!("aporia: the run finished but the archive was not written: {e}");
            Exit::Archive
        }
    }
}

/// Does this model declare values only a program can supply?
#[must_use]
pub fn needs_adapter(model: &Model) -> bool {
    aporia_runtime::needs_adapter(model)
}

/// What the model is about, and how many points were none of its.
fn assumed(out: &mut String, model: &Model, campaign: &Campaign) {
    if !model.assumptions.is_empty() {
        let _ = writeln!(
            out,
            "assumed  {}  ({} points were drawn again)",
            model
                .assumptions
                .iter()
                .map(|a| a.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            campaign.redrawn
        );
    }
}

/// The report: what ran, how the map came out, and one block per finding up to three.
///
/// Deliberately not the `.apx` finding block from `aporia-store`, whose renderer ends with a
/// `Replay: aporia replay <archive dir>` line. That sentence is true of an archived run and a lie
/// about this one, which writes no archive — so the command prints the same facts in fewer lines and
/// says nothing it cannot stand behind.
fn report(model: &Model, campaign: &Campaign, execution: &str) -> String {
    let mut out = String::new();
    let coverage = campaign.atlas.coverage();
    let _ = writeln!(
        out,
        "model {}  strategy {:?}  seed {}  budget {}",
        campaign.model_name, campaign.config.strategy, campaign.config.seed, campaign.config.budget
    );
    let _ = writeln!(out, "execution  {execution}");
    let _ = writeln!(
        out,
        "campaign {} evaluations  {} instruction steps  {} records  {} decisions",
        campaign.evaluations,
        campaign.instruction_steps,
        campaign.records.len(),
        campaign.decisions.len()
    );
    assumed(&mut out, model, campaign);
    let _ = writeln!(
        out,
        "atlas {} cells ({} leaves)  trusted {:.4}  suspicious {:.4}  unknown {:.4}  resolved {:.4}",
        coverage.cells,
        campaign.atlas.leaf_ids().len(),
        coverage.trusted,
        coverage.suspicious,
        coverage.unknown,
        coverage.resolved()
    );
    if coverage.unplaced > 0 {
        // A measurement the partition cannot place is a defect in the run, not a rounding detail: it
        // contributes to no label, no volume and no finding. Printed only when it happens, because a
        // line that is always `0` teaches a reader to skip it.
        let _ = writeln!(
            out,
            "atlas    {} evaluation(s) fell outside every leaf and are not in any label above",
            coverage.unplaced
        );
    }
    aborted_line(campaign, &mut out);
    let _ = writeln!(out, "calibration {}", campaign.calibrator.describe());
    channel_lines(campaign, &mut out);
    let _ = writeln!(out, "findings {}", campaign.findings.len());
    for (i, f) in campaign.findings.iter().take(3).enumerate() {
        let label = campaign
            .atlas
            .cell(f.cell)
            .map_or("UNKNOWN", |c| label_text(c.label));
        let _ = writeln!(
            out,
            "  #{i} cell c{}  {label}  risk {:.3} (online {:.3})  {} samples",
            f.cell, f.final_risk, f.online_risk, f.samples
        );
        let _ = writeln!(out, "     region   {}", region_text(model, &f.bounds));
        // The loudest item, quoted in full: "why is this suspicious" is the question a reader has,
        // and the channel names are the report's own, not a paraphrase of them.
        match f
            .evidence
            .iter()
            .max_by(|a, b| a.strength.total_cmp(&b.strength))
        {
            Some(e) => {
                let _ = writeln!(
                    out,
                    "     loudest  {:<11} {:<18} strength {:.3}  {}",
                    e.channel.name(),
                    e.subject.key(),
                    e.strength,
                    e.detail
                );
            }
            None => {
                let _ = writeln!(out, "     loudest  (no evidence attached)");
            }
        }
        let _ = writeln!(
            out,
            "     evidence {} items, {} distinct claims",
            f.evidence.len(),
            {
                let mut keys: Vec<String> = f.evidence.iter().map(|e| e.subject.key()).collect();
                keys.sort();
                keys.dedup();
                keys.len()
            }
        );
    }
    if campaign.findings.len() > 3 {
        let _ = writeln!(
            out,
            "  … and {} further finding(s) not printed",
            campaign.findings.len() - 3
        );
    }
    let _ = writeln!(out, "verdict {}", verdict_text(campaign));
    // The sentence this project refuses to leave out: the atlas reports evidence, not proof.
    out.push_str(
        "note TRUSTED means no current evidence of a problem under the tested assumptions and\n     evidence model; it does not mean proven correct.\n",
    );
    out
}

/// How many evaluations the interpreter cut off at its step budget. Printed only when it happens:
/// those evaluations did not finish, their outputs are not results, and each one is a finding of its
/// own, so the count belongs next to the totals.
fn aborted_line(campaign: &Campaign, out: &mut String) {
    let aborted = campaign
        .records
        .items
        .iter()
        .filter(|o| o.flags.step_budget)
        .count();
    if aborted > 0 {
        let _ = writeln!(
            out,
            "aborted  {aborted}/{} evaluations hit the step budget ({} steps) and were not completed",
            campaign.records.len(),
            campaign.config.max_steps_per_evaluation
        );
    }
}

/// The verdict line. "Nothing found" from a channel that never looked is not a clean bill, and the
/// verdict is the line people copy, so it names the channels that did not run.
fn verdict_text(campaign: &Campaign) -> String {
    if !campaign.findings.is_empty() {
        return "SUSPICIOUS regions reported".to_string();
    }
    let silent: Vec<&str> = aporia_evidence::Channel::ALL
        .into_iter()
        .filter(|c| campaign.applied[c.index()] == 0)
        .map(aporia_evidence::Channel::name)
        .collect();
    if silent.is_empty() {
        return "nothing suspicious under the evidence model that ran".to_string();
    }
    format!(
        "nothing suspicious under the evidence model that ran — but {} did not run, so what only \
         {} would show was not looked for",
        silent.join(", "),
        if silent.len() == 1 { "it" } else { "they" }
    )
}

/// One line per channel: what it ran on and what it produced. `applied` is counted where the work
/// happened, so a zero is a fact about this campaign (rate off, or an execution path that cannot
/// answer), not a setting echoed back.
fn channel_lines(campaign: &Campaign, out: &mut String) {
    for channel in aporia_evidence::Channel::ALL {
        let i = channel.index();
        let readings = campaign
            .evidence
            .iter()
            .filter(|e| e.channel == channel)
            .count();
        let _ = writeln!(
            out,
            "channel  {:<12} applied {:>5}  readings {:>5}{}",
            channel.name(),
            campaign.applied[i],
            readings,
            if campaign.applied[i] == 0 {
                "  (did not run)"
            } else {
                ""
            }
        );
    }
}

/// A cell's bounds with the model's own parameter names, so a reader can put the coordinates back
/// into the file they wrote.
fn region_text(model: &Model, bounds: &[[f64; 2]]) -> String {
    bounds
        .iter()
        .enumerate()
        .map(|(i, [lo, hi])| {
            let name = model
                .params
                .get(i)
                .map_or_else(|| format!("p{i}"), |p| p.name.clone());
            format!("{name} in [{lo}, {hi}]")
        })
        .collect::<Vec<_>>()
        .join("  ")
}
