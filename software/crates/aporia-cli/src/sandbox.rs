//! `aporia sandbox`: run one command the way an investigation would run it.
//!
//! "Will my test suite work in there?" should not need a model to answer. This is the same view, limits,
//! environment and copy that `run_command` gives a program, around one command that a person typed. The
//! copy is removed afterwards, so nothing the program does reaches the project.

use crate::flags::{Cursor, Defaults, StartFlags};
use crate::refuse::unknown_flag;
use aporia_agent::dependencies::Dependencies;
use aporia_agent::isolation::{IsolationConfig, IsolationSettings, Role};
use aporia_sandbox::{
    CopyReport, ExecOutcome, ExecSpec, ExecStatus, NetworkAccess, ResourceLimits, Sandbox, exec_in,
    minimal_environment,
};
use std::io::Write;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: aporia sandbox DIR [flags] -- PROGRAM [ARGS]
  Run one command in a copy of DIR, in the box an investigation's programs run in: it sees the copy, the
  system's own directories and the toolchains, it has no network, and the copy is removed afterwards.
  What it prints is shown when it ends.
  --timeout MS              stop it after this long (default 120000)
  --include-file NAME       put this file in the copy although it holds credentials; repeat for more
  --no-dependencies         do not show it what is installed for the project
  --allow-network           give it the network
  --allow-host HOST         give it only this host; repeat for more
  --allow-private-addresses let --allow-host reach private addresses
  --expose-ro PATH          let it read one more directory; repeat for more
  --require-hardening       refuse to run without Landlock and seccomp
  --seccomp-profile NAME    denylist (default) or allowlist
  --allow-degraded-sandbox  run it even where the box cannot be built
  exit: the program's own status; 124 it ran out of time, 125 aporia could not run it (the reason is
        printed), 128 and the signal's number when a signal ended it
";

const DEFAULT_TIMEOUT_MS: u64 = 120_000;
/// Of a longer output the beginning and the end are shown.
const OUTPUT_LIMIT: u64 = 4 * 1024 * 1024;

const TIMED_OUT: i32 = 124;
const NOT_RUN: i32 = 125;

/// The flags of the shared parser that mean something here. The rest of them are about a session.
const SHARED: [&str; 8] = [
    "--timeout",
    "--allow-network",
    "--allow-host",
    "--allow-private-addresses",
    "--expose-ro",
    "--require-hardening",
    "--seccomp-profile",
    "--allow-degraded-sandbox",
];

struct Request {
    directory: PathBuf,
    argv: Vec<String>,
    timeout_ms: u64,
    isolation: IsolationConfig,
    include_files: Vec<String>,
}

/// The command. Returns the status to exit with, which is the program's own when it ran.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    // Only before `--`: after it, `--help` is an argument of the program.
    let own = args.split(|word| word == "--").next().unwrap_or(&[]);
    if own.iter().any(|word| word == "--help" || word == "-h") {
        let _ = write!(out, "{USAGE}");
        return 0;
    }
    match parse(args).and_then(|request| run(&request, err)) {
        Ok(outcome) => show(&outcome, out, err),
        Err(reason) => {
            let _ = writeln!(err, "aporia sandbox: {reason}");
            NOT_RUN
        }
    }
}

fn parse(args: &[String]) -> Result<Request, String> {
    const SEE: &str = "see `aporia sandbox --help`";
    let split = args
        .iter()
        .position(|word| word == "--")
        .ok_or_else(|| format!("put `--` before the program to run; {SEE}"))?;
    let argv = args[split + 1..].to_vec();
    if argv.first().is_none_or(String::is_empty) {
        return Err(format!("no program after `--`; {SEE}"));
    }
    let mut flags = StartFlags::new(Defaults {
        max_turns: 1,
        max_tool_calls: 1,
        timeout_ms: DEFAULT_TIMEOUT_MS,
        can_ask_network: false,
    });
    let mut dependencies = true;
    let mut include_files = Vec::new();
    let mut cursor = Cursor::new(&args[..split]);
    while let Some(word) = cursor.next_word() {
        if word == "--no-dependencies" {
            dependencies = false;
        } else if word == "--include-file" {
            include_files.push(cursor.value(word)?);
        } else if SHARED.contains(&word) {
            flags.accept(word, &mut cursor)?;
        } else if word.starts_with("--") {
            return Err(unknown_flag(word, USAGE));
        } else {
            flags.positional(word)?;
        }
    }
    let timeout_ms = flags.timeout()?;
    let mut isolation = flags.isolation()?;
    isolation.project_dependencies = dependencies;
    Ok(Request {
        directory: flags
            .project
            .ok_or_else(|| format!("which directory? {SEE}"))?,
        argv,
        timeout_ms,
        isolation,
        include_files,
    })
}

fn run(request: &Request, err: &mut dyn Write) -> Result<ExecOutcome, String> {
    let instrument =
        std::env::current_exe().map_err(|error| format!("cannot find this executable: {error}"))?;
    let place = Place::new()?;
    let (sandbox, copy) = Sandbox::create_including(
        &request.directory,
        &place.0.join("workspace"),
        &request.include_files,
    )
    .map_err(|error| error.to_string())?;
    for entry in &copy.left_out {
        let _ = writeln!(
            err,
            "aporia sandbox: not in the copy: {}: {}",
            entry.path, entry.reason
        );
    }
    let installed = installed(request, &sandbox, &copy)?;
    let settings =
        IsolationSettings::new(request.isolation.clone(), &place.0).with_dependencies(&installed);
    let policy = settings.policy(
        Role::Project,
        sandbox.root(),
        &request.directory,
        &instrument,
        None,
    )?;
    let offline = request.isolation.network == NetworkAccess::Denied
        && request.isolation.network_hosts.is_none();
    let mut spec = ExecSpec::new(request.argv.clone())
        .with_timeout(request.timeout_ms)
        .with_output_limit(OUTPUT_LIMIT)
        .with_limits(ResourceLimits::standard(request.timeout_ms), &instrument)
        .with_env_allowlist(minimal_environment());
    for (name, value) in
        installed.environment(sandbox.root(), std::env::var_os("PATH").as_deref(), offline)
    {
        spec = spec.with_env(&name, &value);
    }
    Ok(exec_in(
        sandbox.root(),
        &spec.with_isolation(policy, &instrument),
    ))
}

/// What is installed for the project, with the part of it that has to be copied put in place.
fn installed(
    request: &Request,
    sandbox: &Sandbox,
    copy: &CopyReport,
) -> Result<Dependencies, String> {
    if !request.isolation.project_dependencies {
        return Ok(Dependencies::default());
    }
    let found = Dependencies::find(&request.directory, copy, |name| {
        std::env::var(name).ok().filter(|value| !value.is_empty())
    });
    for directory in found.to_copy() {
        sandbox
            .copy_installed(&request.directory, directory)
            .map_err(|error| format!("cannot copy {directory}: {error}"))?;
    }
    Ok(found)
}

/// Print what the program printed, then on stderr how it was confined and, if it was not simply an exit, how
/// it ended.
fn show(outcome: &ExecOutcome, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let _ = out.write_all(outcome.stdout.text.as_bytes());
    let _ = out.flush();
    let _ = err.write_all(outcome.stderr.text.as_bytes());
    let _ = writeln!(err, "aporia sandbox: {}", outcome.isolation.describe());
    let (status, said) = match &outcome.status {
        ExecStatus::Completed => match (outcome.exit_code, outcome.signal) {
            (Some(code), _) => (code, None),
            (None, Some(signal)) => (128 + signal, Some(outcome.ended_by())),
            (None, None) => (NOT_RUN, Some(outcome.ended_by())),
        },
        ExecStatus::LaunchFailed(reason) => (NOT_RUN, Some(reason.clone())),
        ExecStatus::Timeout | ExecStatus::Cancelled => (
            TIMED_OUT,
            Some(format!(
                "stopped after {} ms; --timeout allows more",
                outcome.duration_ms
            )),
        ),
    };
    if let Some(said) = said {
        let _ = writeln!(err, "aporia sandbox: {said}");
    }
    status
}

/// Where the copy lives while the program runs.
struct Place(PathBuf);

impl Place {
    fn new() -> Result<Self, String> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let root: &Path = &std::env::temp_dir();
        let root = root.join(format!("aporia-sandbox-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&root)
            .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
        Ok(Self(root))
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
