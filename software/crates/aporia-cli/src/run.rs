//! The commands that turn a model into a Trust Atlas, and one that turns an archive back into one.
//!
//! Two steps, kept apart on purpose. [`load_model`] turns a file into a verified A-IR model, and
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
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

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

/// What the process exits with, and what the number is claiming.
///
/// `Clean` and `Suspicious` are both *successful* runs: the analysis happened and the report is on
/// stdout. They are separated because a CI job wants to fail on the second one. `Input` means APORIA
/// never got to look at a model — the file could not be read, or it did not compile, or the A-IR it
/// lowered to failed verification — and `Usage` means no analysis was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Clean,
    Suspicious,
    Usage,
    Input,
    /// The model's values come from a program, and the program stopped answering. The report was
    /// still written, because where a run broke is information, but the map is not a result: after
    /// this point every unanswered point is a non-answer, and the atlas is describing a broken pipe.
    Program,
    /// An archive file no longer matches the digest the manifest recorded for it. This is not a
    /// scientific failure — it means the bytes are not the ones that were written.
    Integrity,
    /// The archive is intact and re-executing it does not agree. Different status on purpose: this
    /// one says the arithmetic moved, which is a result about the build.
    Mismatch,
    /// The analysis succeeded and the archive could not be written. Kept separate from both because a
    /// caller who asked for the artefact and did not get it needs to know, and a report on stdout
    /// that looks complete must not talk them out of it.
    Archive,
    /// Two archives were compared and at least one field disagreed. Separate from `Suspicious`
    /// because it is not a claim about a model: a difference between two runs says nothing about
    /// whether either of them found a region worth trusting less.
    Differing,
    /// Two archives were compared and their comparable fields agreed, but a section could not be
    /// asked at all -- regions from different parameter spaces, for instance. Not `Clean`, because a
    /// comparison that was not completed has not found the pair to be the same.
    Incomplete,
    /// `aporia investigate`: the plan was printed and refused, or approval was unavailable.
    Refused,
    /// `aporia investigate`: the provider or the orchestrator could not finish the investigation.
    Provider,
    /// `aporia investigate`: the budget ran out before a delivery; the record is incomplete.
    Budget,
    /// `aporia investigate`: the record could not be written.
    Record,
}

impl Exit {
    #[must_use]
    pub fn code(self) -> i32 {
        match self {
            Self::Clean => 0,
            Self::Suspicious => 1,
            Self::Usage => 2,
            Self::Input => 3,
            Self::Program => 4,
            Self::Integrity => 5,
            Self::Mismatch => 6,
            Self::Archive => 7,
            Self::Differing => 8,
            Self::Incomplete => 9,
            Self::Refused => 10,
            Self::Provider => 11,
            Self::Budget => 12,
            Self::Record => 13,
        }
    }
}

/// A model that compiled and verified, with everything the input step learned on the way.
#[derive(Debug)]
pub struct Loaded {
    pub model: Model,
    /// The model's own name, as the author wrote it.
    pub name: String,
    /// The source text, kept because an archive stores it and a reader of the archive has to be able
    /// to see the file that produced the numbers, not only the A-IR it lowered to.
    pub text: String,
    /// Warnings from the front end and the verifier. Kept separate from errors because they did not
    /// stop the model from existing, and a run that hides them is a run whose numbers a reader cannot
    /// audit.
    pub notices: Vec<String>,
    /// What the two sides of each rule are counted in.
    pub rule_units: Vec<aporia_dsl::units::Unit>,
}

/// Read a `.ap` file and lower it, refusing anything that does not survive both the checker and the
/// A-IR verifier.
pub fn load_model(path: &Path) -> Result<Loaded, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    compile_model(&path.display().to_string(), text)
}

/// Lower the text of a model that came from `path`, or from somewhere else that has a name.
pub fn compile_model(path: &str, text: String) -> Result<Loaded, String> {
    let named = Path::new(path)
        .file_name()
        .map_or_else(|| "model.ap".to_string(), |n| n.display().to_string());
    let source = aporia_dsl::span::Source::new(&named, text);
    let text_for_archive = source.text().to_string();
    let compiled = aporia_dsl::lower::compile(&named, source.text());
    if compiled.diagnostics.has_errors() {
        return Err(format!(
            "{path} did not compile:\n{}",
            compiled.diagnostics.render_all(&source)
        ));
    }
    // Anything short of an error still gets shown: a warning is the front end saying it had to make a
    // judgement, and a report whose reader cannot see that judgement is not inspectable.
    let mut notices: Vec<String> = Vec::new();
    if !compiled.diagnostics.is_empty() {
        notices.push(compiled.diagnostics.render_all(&source));
    }
    let rule_units = compiled.rule_units.clone();
    let model = compiled
        .into_model()
        .ok_or_else(|| format!("{path} produced no model"))?;
    let report = aporia_ir::verify(&model);
    if !report.is_ok() {
        return Err(format!(
            "{path} lowered to A-IR that does not verify:\n{}",
            report
                .errors
                .iter()
                .map(|e| format!("  {e}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    for w in &report.warnings {
        notices.push(format!("warning: {w}"));
    }
    Ok(Loaded {
        text: text_for_archive,
        name: model.name.clone(),
        model,
        notices,
        rule_units,
    })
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
