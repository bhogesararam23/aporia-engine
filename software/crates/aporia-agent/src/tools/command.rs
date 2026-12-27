//! Running a project program inside the workspace, under the approved scope.
//!
//! The model names a program and its arguments; the host decides whether that program may run,
//! where it may run, how long it may take, what it may see of the environment, and what counts
//! as its output. There is no shell: the argv is the command, so a separator in an argument is a
//! character in an argument. A nonzero exit is a failure the model can read and react to, with
//! the captured streams and their digests attached -- never a silent success.

use super::compare::compare;
use super::result::{ArtifactRef, ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::json;
use crate::scope::{Risk, validate_program};
use aporia_sandbox::{
    Captured, ExecOutcome, ExecSpec, ExecStatus, LimitReport, ResourceLimits, exec_in_with_cancel,
};
use aporia_store::Json;
use aporia_store::digest::sha256_hex;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

/// How a run that exited 0 without writing what it declared is worded; the change check knows it by this.
pub(crate) const NOT_PRODUCED: &str = "was not produced";
const OUTPUT_LIMIT: usize = 32 * 1024;
const DEFAULT_TIMEOUT_MS: u64 = 60_000;
const MAX_TIMEOUT_MS: u64 = 1_800_000;
const DEFAULT_OUTPUT_LIMIT: u64 = 256 * 1024;
const MAX_OUTPUT_LIMIT: u64 = 1024 * 1024;
const MAX_ARGV: usize = 32;
const MAX_ENV: usize = 16;
const MAX_ARTIFACTS: usize = 16;
const EXCERPT: usize = 6000;
/// The line above a failed command's stdout, when it also wrote to stderr.
pub(crate) const STDOUT: &str = "stdout:";
/// What the lines about limits and isolation may take of a successful command's text.
const HEADER: usize = 4 * 1024;

/// The limits of one command as the record keeps them: what was asked, whether it was applied, and
/// what is known not to be enforced. Never a claim of enforcement the sandbox did not make.
fn limits_json(report: &LimitReport) -> Json {
    Json::object(vec![
        (
            "requested",
            Json::object(
                report
                    .requested
                    .iter()
                    .map(|(name, value)| (name.as_str(), Json::count(*value)))
                    .collect(),
            ),
        ),
        ("applied", Json::Bool(report.applied)),
        (
            "notes",
            Json::Arr(report.notes.iter().map(Json::text).collect()),
        ),
    ])
}

/// Register the execution tool.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(RunCommand::new()))
}

struct RunCommand {
    meta: ToolMeta,
}

impl RunCommand {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "run_command",
                "Run a project program in the workspace (argv, no shell). The program must be approved. Returns exit status, captured output, digests, duration and any declared artefacts. After you changed project files it also says what the same command does with the original ones.",
                r#"{"type":"object","properties":{"argv":{"type":"array","items":{"type":"string"},"minItems":1,"maxItems":32},"cwd":{"type":"string","description":"directory inside the workspace; default the workspace root"},"timeout_ms":{"type":"integer","minimum":1,"maximum":1800000,"description":"default 60000; ask for more for a build or a long test suite"},"output_limit":{"type":"integer","minimum":1,"maximum":1048576},"env":{"type":"object","description":"extra environment variables for this command"},"artifacts":{"type":"array","items":{"type":"string"},"maxItems":16,"description":"relative paths the command is expected to produce"}},"required":["argv"],"additionalProperties":false}"#,
                Risk::Execute,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for RunCommand {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    // One linear sequence of checks and one execution; splitting it would hide the order in
    // which the permissions are consulted.
    #[allow(clippy::too_many_lines)]
    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let argv = json::string_array(fields, "argv")?;
        if argv.is_empty() || argv.len() > MAX_ARGV {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("argv must have 1 to {MAX_ARGV} items"),
            ));
        }
        let program = argv[0].clone();
        validate_program(&program).map_err(ToolFailure::from)?;
        for argument in &argv[1..] {
            if argument.is_empty() || argument.len() > 4096 || argument.contains('\0') {
                return Err(ToolFailure::new(
                    ErrorClass::InvalidArguments,
                    "an argument is empty, too long, or contains NUL",
                ));
            }
        }

        let scope = context.scope().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Denied,
                "no execution scope has been approved in this session",
            )
        })?;
        if !scope.permits_exec(&program) {
            return Err(ToolFailure::new(
                ErrorClass::Denied,
                format!(
                    "`{program}` is not in the approved scope; ask for it to be approved before running it"
                ),
            ));
        }

        let working_directory = match json::optional_string(fields, "cwd")? {
            Some(cwd) => {
                let resolved = context.sandbox().resolve(cwd).map_err(|error| {
                    ToolFailure::new(ErrorClass::Denied, format!("{cwd}: {error}"))
                })?;
                if !resolved.is_dir() {
                    return Err(ToolFailure::new(
                        ErrorClass::NotFound,
                        format!("`{cwd}` is not a directory in the workspace"),
                    ));
                }
                resolved
            }
            None => context.sandbox().root().to_path_buf(),
        };

        let timeout_ms = json::optional_u64(fields, "timeout_ms")?.unwrap_or(DEFAULT_TIMEOUT_MS);
        let output_limit =
            json::optional_u64(fields, "output_limit")?.unwrap_or(DEFAULT_OUTPUT_LIMIT);
        let timeout_ms = context.within_the_session(timeout_ms.min(MAX_TIMEOUT_MS));
        let asked = Asked {
            argv: argv.clone(),
            environment: extra_environment(fields)?,
            timeout_ms,
            output_limit: output_limit.min(MAX_OUTPUT_LIMIT),
        };
        // Before the command, which may write what only the changed files produce.
        let copy = context.original_copy();
        let root = context.sandbox().root().to_path_buf();
        let spec = asked.spec(context, &root)?;
        let outcome = exec_in_with_cancel(&working_directory, &spec, Some(context.cancel_flag()));
        let compared = copy.and_then(|copy| {
            let directory = copy.join(working_directory.strip_prefix(&root).ok()?);
            let spec = asked.in_place_of(&root, &copy).spec(context, &copy).ok()?;
            compare(context, &copy, &directory, &spec, &outcome)
        });
        let mut data = Json::object(vec![
            ("argv", Json::Arr(argv.iter().map(Json::text).collect())),
            (
                "cwd",
                Json::text(working_directory.to_string_lossy().to_string()),
            ),
            ("duration_ms", Json::count(outcome.duration_ms)),
            ("stdout_sha256", Json::text(outcome.stdout.sha256.clone())),
            ("stderr_sha256", Json::text(outcome.stderr.sha256.clone())),
            ("stdout_bytes", Json::count(outcome.stdout.bytes)),
            ("stderr_bytes", Json::count(outcome.stderr.bytes)),
            ("limits", limits_json(&outcome.limits)),
            ("isolation", outcome.isolation.to_json()),
        ]);

        match outcome.status {
            ExecStatus::Completed => {
                // A process killed by a signal has no exit code: record that as null plus the
                // signal, never as 0, which is the value that means success.
                let mut ending = vec![(
                    "exit_code",
                    outcome
                        .exit_code
                        .map_or(Json::Null, |code| Json::count(u64::from(code as u32))),
                )];
                if let Some(signal) = outcome.signal {
                    ending.push(("signal", Json::count(signal as u64)));
                }
                data = merge(data, Json::object(ending));
                if outcome.exit_code == Some(0) {
                    let mut text = String::new();
                    let _ = writeln!(
                        text,
                        "`{}` exited 0 in {} ms",
                        argv.join(" "),
                        outcome.duration_ms
                    );
                    // The journal keeps a result's text and not its data, so this line is how the
                    // persisted record names the limits the command ran under.
                    let _ = writeln!(text, "limits: {}", outcome.limits.describe());
                    let _ = writeln!(text, "isolation: {}", outcome.isolation.describe());
                    if let Some(compared) = &compared {
                        let _ = writeln!(text, "{}", compared.text());
                    }
                    let (stdout, stderr) = streams(&outcome, OUTPUT_LIMIT - HEADER);
                    for (name, shown) in [("stdout", stdout), ("stderr", stderr)] {
                        if !shown.is_empty() {
                            let _ = writeln!(text, "{name}:\n{shown}");
                        }
                    }
                    let artifacts = declared_artifacts(context, fields)?;
                    if !artifacts.is_empty() {
                        let _ = writeln!(text, "artefacts:");
                        for artifact in &artifacts {
                            let _ = writeln!(text, "- {} {}", artifact.path, artifact.sha256);
                        }
                    }
                    data = merge(
                        data,
                        Json::object(vec![(
                            "artifacts",
                            Json::Arr(artifacts.iter().map(ArtifactRef::to_json).collect()),
                        )]),
                    );
                    return Ok(ToolOutput {
                        text,
                        data,
                        artifacts,
                    });
                }
                let excerpt = excerpt(&outcome);
                let mut message = format!("`{}` {}: {excerpt}", argv.join(" "), outcome.ended_by());
                // A failing command's text is what the record keeps, so a limit that was not
                // applied, or that is what ended the command, is named there; routine runs are not
                // padded with it.
                if outcome.limit_hit().is_some() || !outcome.limits.applied {
                    let _ = write!(message, " [limits: {}]", outcome.limits.describe());
                }
                // An isolation that was anything less than enforced is said where the failure is
                // read, so a command that failed *because* it could not see a file is explainable.
                if outcome.isolation.level != aporia_sandbox::IsolationLevel::Enforced {
                    let _ = write!(message, " [isolation: {}]", outcome.isolation.describe());
                }
                if let Some(advice) = one_level_out(
                    context.sandbox().root(),
                    &working_directory,
                    &argv,
                    &excerpt,
                ) {
                    let _ = write!(message, " [paths: {advice}]");
                }
                // A command that failed because the host allow-list refused a host says which, where the
                // failure is read: "failed to download" alone does not tell the model or the person that
                // adding a name to the list is the remedy.
                if let Some(hosts) = denied_by_the_allow_list(&outcome.isolation) {
                    let _ = write!(
                        message,
                        " [network: the host allow-list refused {hosts}; a plan or --allow-host must name what the program needs]"
                    );
                }
                if let Some(compared) = &compared {
                    let _ = write!(message, "\n[{}]", compared.text());
                }
                Err(ToolFailure::new(ErrorClass::Execution, message).with_data(data))
            }
            ExecStatus::LaunchFailed(reason) => Err(ToolFailure::new(
                ErrorClass::Execution,
                format!(
                    "`{}` could not be started: {reason} [isolation: {}]",
                    argv.join(" "),
                    outcome.isolation.describe()
                ),
            )
            .with_data(data)),
            ExecStatus::Timeout => Err(ToolFailure::new(
                ErrorClass::Timeout,
                format!(
                    "`{}` did not finish within {timeout_ms} ms and was killed{}{}",
                    argv.join(" "),
                    longer(context, timeout_ms),
                    match excerpt(&outcome) {
                        said if said.trim().is_empty() => String::new(),
                        said => format!("\nuntil then it wrote:\n{said}"),
                    }
                ),
            )
            .with_data(data)),
            ExecStatus::Cancelled => Err(ToolFailure::new(
                ErrorClass::Cancelled,
                format!("`{}` was cancelled", argv.join(" ")),
            )
            .with_data(data)),
        }
    }
}

/// A command as it was asked for, to be run on one copy of the project or the other.
pub(super) struct Asked {
    pub argv: Vec<String>,
    pub environment: Vec<(String, String)>,
    pub timeout_ms: u64,
    pub output_limit: u64,
}

impl Asked {
    pub(super) fn spec(
        &self,
        context: &ToolContext,
        workspace: &Path,
    ) -> Result<ExecSpec, ToolFailure> {
        let mut limits = ResourceLimits::standard(self.timeout_ms);
        if ["lake", "lean"].contains(&self.argv[0].as_str()) {
            // Lean sets aside far more memory than it uses, and starts no thread when that is refused.
            limits.memory_bytes = limits.memory_bytes.map(|bytes| bytes.saturating_mul(8));
        }
        let mut spec = ExecSpec::new(self.argv.clone())
            .with_timeout(self.timeout_ms)
            .with_limits(limits, context.instrument())
            .with_output_limit(self.output_limit)
            .with_env_allowlist(aporia_sandbox::minimal_environment());
        for (name, value) in context.environment_at(workspace, self.environment.clone()) {
            spec = spec.with_env(&name, &value);
        }
        // Last, so that a model-supplied `HOME` cannot undo a private one.
        if let Some(home) = context.private_home() {
            spec = spec.with_env("HOME", &home.to_string_lossy());
        }
        context.isolate_at(workspace, crate::isolation::Role::Project, spec)
    }

    /// The same command where `root` is named `copy`.
    fn in_place_of(&self, root: &Path, copy: &Path) -> Self {
        let (root, copy) = (root.to_string_lossy(), copy.to_string_lossy());
        let moved = |text: &String| text.replace(root.as_ref(), &copy);
        Self {
            argv: self.argv.iter().map(moved).collect(),
            environment: self
                .environment
                .iter()
                .map(|(name, value)| (name.clone(), moved(value)))
                .collect(),
            ..*self
        }
    }
}

/// What to say when a failed program looked for a file one level above the workspace that is in the workspace:
/// a script in the root that names `../src/x.js`. A live model (run 29) wrote that import and then changed
/// everything about the script except that, four runs in a row. Said only of a file that is really there.
fn one_level_out(root: &Path, cwd: &Path, argv: &[String], output: &str) -> Option<String> {
    let slashed = |path: &Path| path.to_string_lossy().replace('\\', "/");
    let output = output.replace('\\', "/");
    let workspace = format!("{}/", root.file_name()?.to_string_lossy());
    let above = format!("{}/", slashed(root.parent()?));
    // `../x` is only wrong from the root itself, so it counts only when a script of the root was started there.
    let root_script = cwd == root
        && argv[1..]
            .iter()
            .any(|argument| !argument.contains(['/', '\\']) && root.join(argument).is_file());
    let starts: &[&str] = if root_script {
        &[above.as_str(), "\"../", "'../", "`../"]
    } else {
        &[above.as_str()]
    };
    for start in starts {
        for (at, _) in output.match_indices(start) {
            let named: &str = output[at + start.len()..]
                .split(|c: char| c.is_whitespace() || "\"'`():,;<>".contains(c))
                .next()
                .unwrap_or("");
            if named.is_empty()
                || named.starts_with(&workspace)
                || named.split('/').any(|part| part == "..")
                || !root.join(named).is_file()
            {
                continue;
            }
            return Some(format!(
                "the program looked for `{named}` one level above the workspace, where nothing of the project is; the workspace has it, and a file in the workspace root reaches it as `./{named}`, not `../{named}`"
            ));
        }
    }
    None
}

/// What to do about a command that ran out of time.
fn longer(context: &ToolContext, timeout_ms: u64) -> String {
    let most = context.within_the_session(MAX_TIMEOUT_MS);
    if most > timeout_ms {
        format!("; run it with a longer `timeout_ms` (at most {most} now), or run a part of it")
    } else {
        "; there is no more time to give it, so run a part of it".to_string()
    }
}

/// The extra variables a command asked for, checked before they are passed on.
fn extra_environment(fields: &json::Fields) -> Result<Vec<(String, String)>, ToolFailure> {
    let Some(value) = json::field(fields, "env") else {
        return Ok(Vec::new());
    };
    let entries = json::fields(value)
        .ok_or_else(|| ToolFailure::new(ErrorClass::InvalidArguments, "env must be an object"))?;
    if entries.len() > MAX_ENV {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("env has more than {MAX_ENV} variables"),
        ));
    }
    let mut out = Vec::new();
    for (name, value) in entries {
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            || name.is_empty()
            || name.starts_with(|c: char| c.is_ascii_digit())
        {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("`{name}` is not a usable environment variable name"),
            ));
        }
        if aporia_sandbox::is_sensitive_env(name) {
            return Err(ToolFailure::new(
                ErrorClass::Denied,
                format!("`{name}` is credential-shaped and is never passed to a program"),
            ));
        }
        let text = value.as_str().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("the value of `{name}` must be a string"),
            )
        })?;
        if text.len() > 1024 || text.contains('\0') {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("the value of `{name}` is too long or contains NUL"),
            ));
        }
        out.push((name.clone(), text.to_string()));
    }
    Ok(out)
}

/// The paths the command said it would produce. A declared path that does not exist is reported
/// as missing rather than quietly dropped.
fn declared_artifacts(
    context: &ToolContext,
    fields: &json::Fields,
) -> Result<Vec<ArtifactRef>, ToolFailure> {
    let Some(value) = json::field(fields, "artifacts") else {
        return Ok(Vec::new());
    };
    let paths = value.as_array().ok_or_else(|| {
        ToolFailure::new(ErrorClass::InvalidArguments, "artifacts must be an array")
    })?;
    if paths.len() > MAX_ARTIFACTS {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("artifacts has more than {MAX_ARTIFACTS} paths"),
        ));
    }
    let mut out = Vec::new();
    for value in paths {
        let name = value.as_str().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::InvalidArguments,
                "each artefact path must be a string",
            )
        })?;
        let resolved = context
            .sandbox()
            .resolve(name)
            .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{name}: {error}")))?;
        if !resolved.exists() {
            return Err(ToolFailure::new(
                ErrorClass::NotFound,
                format!("the declared artefact `{name}` {NOT_PRODUCED}"),
            ));
        }
        out.push(describe_artifact(&resolved, name));
    }
    Ok(out)
}

/// Identify a produced file or directory: a digest over the bytes, or over the sorted digests of
/// the files inside it.
fn describe_artifact(path: &Path, display: &str) -> ArtifactRef {
    let metadata = fs::metadata(path).ok();
    if metadata.as_ref().is_some_and(fs::Metadata::is_file) {
        let bytes = fs::read(path).unwrap_or_default();
        return ArtifactRef {
            kind: "file".to_string(),
            path: display.to_string(),
            sha256: sha256_hex(&bytes),
            bytes: bytes.len() as u64,
        };
    }
    let mut files: Vec<(String, String)> = Vec::new();
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let child = entry.path();
            let Ok(meta) = fs::symlink_metadata(&child) else {
                continue;
            };
            if meta.is_dir() {
                stack.push(child);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            let bytes = fs::read(&child).unwrap_or_default();
            total += bytes.len() as u64;
            let name = child.strip_prefix(path).map_or_else(
                |_| child.to_string_lossy().to_string(),
                |relative| relative.to_string_lossy().replace('\\', "/"),
            );
            files.push((name, sha256_hex(&bytes)));
        }
    }
    files.sort();
    let mut identity = String::new();
    for (name, digest) in &files {
        let _ = writeln!(identity, "{name} {digest}");
    }
    ArtifactRef {
        kind: "directory".to_string(),
        path: display.to_string(),
        sha256: sha256_hex(identity.as_bytes()),
        bytes: total,
    }
}

/// What a program wrote, stdout and stderr, in about `limit` bytes. Each gets half, and what one does not need
/// goes to the other.
fn streams(outcome: &ExecOutcome, limit: usize) -> (String, String) {
    let (stdout, stderr) = (&outcome.stdout, &outcome.stderr);
    let half = limit / 2;
    let share = |other: &Captured| limit - other.text.trim_end().len().min(half);
    (
        crate::text::ends(&stdout.text, stdout.bytes, share(stderr)),
        crate::text::ends(&stderr.text, stderr.bytes, share(stdout)),
    )
}

/// The output of a command that failed, as its message carries it: stderr, and then stdout under its name,
/// because a test runner reports there while its build writes to stderr.
pub(super) fn excerpt(outcome: &ExecOutcome) -> String {
    let (stdout, stderr) = streams(outcome, EXCERPT);
    match (stderr.trim().is_empty(), stdout.trim().is_empty()) {
        (true, _) => stdout,
        (false, true) => stderr,
        (false, false) => format!("{stderr}\n{STDOUT}\n{stdout}"),
    }
}

fn merge(base: Json, extra: Json) -> Json {
    match (base, extra) {
        (Json::Obj(mut fields), Json::Obj(others)) => {
            for (name, value) in others {
                fields.push((name, value));
            }
            Json::Obj(fields)
        }
        (base, _) => base,
    }
}

/// The hosts the filtering proxy refused during a command, as the report names them, if it refused any.
fn denied_by_the_allow_list(report: &aporia_sandbox::IsolationReport) -> Option<String> {
    report
        .fact("net_filter_denied_hosts")
        .filter(|hosts| !hosts.is_empty())
        .map(|hosts| hosts.replace(',', ", "))
}

#[cfg(test)]
mod allow_list_tests {
    use super::*;
    use aporia_sandbox::{IsolationReport, NetworkAccess};

    fn report(facts: &[(&str, &str)]) -> IsolationReport {
        IsolationReport::enforced(
            facts
                .iter()
                .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
                .collect(),
            NetworkAccess::Denied,
        )
    }

    #[test]
    fn a_refused_host_is_named_and_nothing_is_said_when_none_was() {
        let refused = report(&[
            ("net_filter_hosts", "index.crates.io"),
            ("net_filter_denied", "2"),
            (
                "net_filter_denied_hosts",
                "static.crates.io:443,example.org:443",
            ),
        ]);
        assert_eq!(
            denied_by_the_allow_list(&refused).as_deref(),
            Some("static.crates.io:443, example.org:443")
        );
        let clean = report(&[
            ("net_filter_hosts", "index.crates.io"),
            ("net_filter_denied", "0"),
        ]);
        assert_eq!(denied_by_the_allow_list(&clean), None);
        assert_eq!(denied_by_the_allow_list(&report(&[])), None);
        assert_eq!(
            denied_by_the_allow_list(&IsolationReport::not_requested()),
            None
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_looked_for_one_level_too_high_is_named_only_when_the_workspace_has_it() {
        let outer = std::env::temp_dir().join(format!("aporia-onelevel-{}", std::process::id()));
        let root = outer.join("workspace");
        fs::create_dir_all(root.join("src")).expect("directories");
        fs::create_dir_all(root.join("test")).expect("directories");
        for file in ["src/x.js", "check.js", "test/x_test.js"] {
            fs::write(root.join(file), b"1").expect("file");
        }
        let said = |cwd: &Path, script: &str, output: &str| {
            one_level_out(&root, cwd, &["node".into(), script.into()], output)
        };
        let above = outer.to_string_lossy().to_string();

        let imported = format!(
            "Cannot find module '{above}/src/x.js' imported from {above}/workspace/check.js"
        );
        let advice = said(&root, "check.js", &imported).expect("advice");
        assert!(
            advice.contains("`./src/x.js`, not `../src/x.js`"),
            "{advice}"
        );
        assert!(said(&root, "check.js", "Cannot find module '../src/x.js'").is_some());

        // Right from where the script is, so nothing is known to be wrong with it.
        assert!(said(&root, "test/x_test.js", "bad value in '../src/x.js'").is_none());
        assert!(
            said(
                &root.join("test"),
                "x_test.js",
                "bad value in '../src/x.js'"
            )
            .is_none()
        );
        // Not in the workspace either, or already inside it.
        assert!(said(&root, "check.js", "Cannot find module '../src/y.js'").is_none());
        let inside = format!("SyntaxError in {above}/workspace/src/x.js:3");
        assert!(said(&root, "check.js", &inside).is_none());
        fs::remove_dir_all(&outer).expect("cleaned");
    }
}
