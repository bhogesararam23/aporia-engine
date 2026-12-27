//! The instrument, as two capabilities among the agent's tools: `instrument_run` samples a model and
//! maps where it can be trusted, and `prove_model` decides its rules for every input.
//!
//! The instrument keeps its process boundary: the agent starts the `aporia` binary inside the
//! workspace and reads the archive the instrument wrote. The archive contract is the
//! instrument's, not the agent's -- a claim this application produces can still be replayed with
//! the instrument's own tools. The archive path never replaces an existing archive.

use super::result::{ArtifactRef, ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::json;
use crate::scope::Risk;
use aporia_sandbox::{ExecOutcome, ExecSpec, ExecStatus, exec_in_with_cancel};
use aporia_store::Json;
use aporia_store::digest::sha256_hex;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const OUTPUT_LIMIT: usize = 32 * 1024;
const INSTRUMENT_TIMEOUT_MS: u64 = 300_000;
const MAX_BUDGET: u64 = 100_000;
const MAX_ARCHIVE_FILES: u64 = 10_000;

/// Register the instrument tool.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(InstrumentRun::new()))?;
    registry.register(Box::new(ProveModel::new()))
}

/// The `.ap` file a call names, if there is one in the workspace.
fn model_file(context: &ToolContext, fields: &[(String, Json)]) -> Result<String, ToolFailure> {
    let model = json::string(fields, "model")?.to_string();
    if !model.to_ascii_lowercase().ends_with(".ap") {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("`{model}` is not a .ap model file"),
        ));
    }
    let path = context
        .sandbox()
        .resolve(&model)
        .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{model}: {error}")))?;
    if !path.is_file() {
        return Err(ToolFailure::new(
            ErrorClass::NotFound,
            format!("`{model}` is not a file in the workspace"),
        ));
    }
    Ok(model)
}

/// Start the `aporia` binary in the sandbox and wait for it. Without an answer in time, or without a
/// start, that is the failure.
fn launch(
    context: &mut ToolContext,
    words: &[&str],
    mut about: Vec<(&str, Json)>,
) -> Result<(ExecOutcome, Json), ToolFailure> {
    let mut argv = vec![context.instrument().to_string_lossy().to_string()];
    argv.extend(words.iter().map(|word| (*word).to_string()));
    let mut spec = ExecSpec::new(argv)
        .with_timeout(INSTRUMENT_TIMEOUT_MS)
        .with_env_allowlist(aporia_sandbox::minimal_environment());
    if let Some(home) = context.private_home() {
        spec = spec.with_env("HOME", &home.to_string_lossy());
    }
    let spec = context.isolate(crate::isolation::Role::Instrument, spec)?;
    let outcome = exec_in_with_cancel(context.sandbox().root(), &spec, Some(context.cancel_flag()));
    about.extend([
        ("duration_ms", Json::count(outcome.duration_ms)),
        ("stdout_sha256", Json::text(outcome.stdout.sha256.clone())),
        ("stderr_sha256", Json::text(outcome.stderr.sha256.clone())),
        ("isolation", outcome.isolation.to_json()),
    ]);
    let data = Json::object(about);
    let failure = match &outcome.status {
        ExecStatus::Completed => return Ok((outcome, data)),
        ExecStatus::LaunchFailed(reason) => ToolFailure::new(
            ErrorClass::Execution,
            format!("the instrument could not be started: {reason}"),
        ),
        ExecStatus::Timeout => ToolFailure::new(
            ErrorClass::Timeout,
            format!("the instrument did not finish within {INSTRUMENT_TIMEOUT_MS} ms"),
        ),
        ExecStatus::Cancelled => {
            ToolFailure::new(ErrorClass::Cancelled, "the instrument run was cancelled")
        }
    };
    Err(failure.with_data(data))
}

struct InstrumentRun {
    meta: ToolMeta,
}

impl InstrumentRun {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "instrument_run",
                "Run the Trust Atlas instrument on a .ap model inside the workspace and record the archive it writes. The instrument is a separate process; its archive contract is unchanged.",
                r#"{"type":"object","properties":{"model":{"type":"string","minLength":1},"budget":{"type":"integer","minimum":1,"maximum":100000},"archive":{"type":"string","minLength":1,"description":"archive directory relative to the workspace; defaults to archives/instrument"}},"required":["model","budget"],"additionalProperties":false}"#,
                Risk::Execute,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for InstrumentRun {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let model = model_file(context, fields)?;
        let budget = json::u64_value(fields, "budget")?;
        if budget == 0 || budget > MAX_BUDGET {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("the budget must be between 1 and {MAX_BUDGET}"),
            ));
        }
        let archive = json::optional_string(fields, "archive")?
            .unwrap_or("archives/instrument")
            .to_string();
        let archive_path = context
            .sandbox()
            .resolve(&archive)
            .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{archive}: {error}")))?;
        if archive_path.exists() {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("the archive `{archive}` already exists; an archive is never replaced"),
            ));
        }
        let (outcome, data) = launch(
            context,
            &[
                "run",
                &model,
                "--budget",
                &budget.to_string(),
                "--archive",
                &archive,
            ],
            vec![
                ("model", Json::text(&model)),
                ("budget", Json::count(budget)),
                ("archive", Json::text(&archive)),
            ],
        )?;
        if outcome.exit_code != Some(0) {
            return Err(refused(&outcome).with_data(data));
        }
        let artifact = archive_artifact(&archive_path, &archive)?;
        let mut text = String::new();
        let _ = writeln!(
            text,
            "the instrument wrote the archive {archive} ({} files, manifest sha256 {})",
            artifact.bytes, artifact.sha256
        );
        if !outcome.stdout.text.is_empty() {
            let _ = writeln!(text, "stdout:\n{}", outcome.stdout.text.trim_end());
        }
        Ok(ToolOutput {
            text,
            data,
            artifacts: vec![artifact],
        })
    }
}

/// What the instrument said when it ended with another status than 0.
fn refused(outcome: &ExecOutcome) -> ToolFailure {
    let excerpt = if outcome.stderr.text.trim().is_empty() {
        outcome.stdout.text.trim()
    } else {
        outcome.stderr.text.trim()
    };
    ToolFailure::new(
        ErrorClass::Execution,
        format!("the instrument {}: {excerpt}", outcome.ended_by()),
    )
}

struct ProveModel {
    meta: ToolMeta,
}

impl ProveModel {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "prove_model",
                "Decide every `require` of a .ap model for ALL inputs of its domain, not for samples: proven, proven to be broken, or undecided, and where. It is a proof (intervals, exact algebra, induction over a loop), not a guess, and it is about the rules as the model states them. Besides `require`, a model can say `solve x in [0, 2] : x ^ 2 = a` (exactly one solution, or `has 3 solutions`), and let states follow a differential equation: `flow 3 { x' = v ... }`. It succeeds only when every rule is proven for every input, and then also says what was proven: compare that with what was meant; otherwise it fails and says where a rule is broken or was left undecided. Reading `real` treats the model as mathematics, `binary64` as the machine calculates.",
                r#"{"type":"object","properties":{"model":{"type":"string","minLength":1},"reading":{"type":"string","enum":["real","binary64"],"description":"defaults to real"}},"required":["model"],"additionalProperties":false}"#,
                Risk::Execute,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for ProveModel {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let model = model_file(context, fields)?;
        let reading = json::optional_string(fields, "reading")?.unwrap_or("real");
        let (outcome, data) = launch(
            context,
            &["prove", &model, "--reading", reading],
            vec![
                ("model", Json::text(&model)),
                ("reading", Json::text(reading)),
            ],
        )?;
        let said = outcome.stdout.text.trim_end();
        // The report quotes the last line of a failure, so the verdict is that line.
        let verdict = match outcome.exit_code {
            Some(0) => {
                // A proof of a statement that was not meant is worth nothing, so what was proven is said
                // back without anybody asking for it.
                let examined = launch(context, &["examine", &model], Vec::new());
                let states = match &examined {
                    Ok((seen, _)) if seen.exit_code == Some(0) => seen.stdout.text.trim_end(),
                    _ => "What the statement says beyond that was not examined.",
                };
                return Ok(ToolOutput {
                    text: format!("every rule is proven for every input\n{said}\n\n{states}"),
                    data,
                    artifacts: Vec::new(),
                });
            }
            Some(1) => "not proven: a rule is broken for some inputs",
            Some(9) => {
                "not proven: nothing is known to be broken, and something was left undecided"
            }
            _ => return Err(refused(&outcome).with_data(data)),
        };
        let failure = ToolFailure::new(ErrorClass::Execution, format!("{said}\n{verdict}"));
        Err(failure.with_data(data))
    }
}

/// Identify the archive the instrument wrote: the manifest's digest and the number of files.
fn archive_artifact(root: &Path, display: &str) -> Result<ArtifactRef, ToolFailure> {
    let manifest = root.join("manifest.json");
    if !manifest.is_file() {
        return Err(ToolFailure::new(
            ErrorClass::Execution,
            "the instrument exited successfully but wrote no archive manifest",
        ));
    }
    let bytes = fs::read(&manifest).map_err(|error| {
        ToolFailure::new(
            ErrorClass::Io,
            format!("the archive manifest cannot be read: {error}"),
        )
    })?;
    let files = count_files(root);
    Ok(ArtifactRef {
        kind: "instrument_archive".to_string(),
        path: format!("workspace/{}", display.replace('\\', "/")),
        sha256: sha256_hex(&bytes),
        bytes: files,
    })
}

fn count_files(root: &Path) -> u64 {
    let mut count = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                stack.push(entry.path());
                continue;
            }
            if kind.is_file() {
                count += 1;
                if count >= MAX_ARCHIVE_FILES {
                    return count;
                }
            }
        }
    }
    count
}
