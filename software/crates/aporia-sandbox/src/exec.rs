//! Running a program the sandbox was asked to run.
//!
//! There is no shell: `argv` is the command, so a semicolon in a filename is a semicolon in a
//! filename. The child gets the workspace as its working directory, a scrubbed environment, a
//! deadline and two bounded capture buffers. Retention is bounded; the digest is not -- it covers
//! every byte read, so changing the display cap cannot change the recorded identity of the stream.
//!
//! The timeout kills the process the sandbox launched. A grandchild that survives it can hold the
//! pipes open, which is why draining stops at a deadline of its own and the outcome says whether
//! the capture finished. That limitation is stated again in `documentation/limitations.md`.

use crate::cgroup::{Cgroup, CgroupLimits};
use crate::isolation::{
    IsolationMode, IsolationPolicy, IsolationReport, NetworkAccess, SANDBOX_HOME, SANDBOX_TMP,
};
use crate::limits::{
    IsolationRequest, LAUNCHER_FAILURE, LAUNCHER_PREFIX, LimitReport, ResourceLimits, is_launcher,
    launcher_argv,
};
use aporia_store::digest::Sha256;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// How long to wait for the pipes after the child has ended. A descendant that left the child's
/// process group while holding stdout can keep them open forever; the outcome reports whether both
/// streams reached EOF.
const DRAIN_GRACE: Duration = Duration::from_secs(2);

/// Bytes retained by default from each stream. The digest still covers everything read.
pub const DEFAULT_OUTPUT_LIMIT: u64 = 1024 * 1024;

/// What a child was asked to run and how long it may run.
#[derive(Clone, Debug)]
pub struct ExecSpec {
    /// The program and its arguments. `argv[0]` is the program; there is no shell.
    pub argv: Vec<String>,
    pub timeout_ms: u64,
    pub output_limit: u64,
    /// Extra variables for this child, applied after the inherited environment is scrubbed.
    pub env: Vec<(String, String)>,
    /// When set, the child inherits ONLY these names (still minus credential-shaped ones).
    /// `None` keeps the name-policy scrub, which is what the first slice's tasks use.
    pub env_allowlist: Option<Vec<String>>,
    /// Kernel limits to put on each process of the command; none by default.
    pub limits: ResourceLimits,
    /// The program that applies `limits` and then becomes the command (see [`crate::limits`]).
    pub launcher: Option<PathBuf>,
    /// The view the command is to get: what it can read, write and reach. `None` is today's
    /// behaviour, a command with the user's own view, and the outcome says `not_requested`.
    pub isolation: Option<IsolationPolicy>,
}

impl ExecSpec {
    #[must_use]
    pub fn new(argv: Vec<String>) -> Self {
        Self {
            argv,
            timeout_ms: 120_000,
            output_limit: DEFAULT_OUTPUT_LIMIT,
            env: Vec::new(),
            env_allowlist: None,
            limits: ResourceLimits::none(),
            launcher: None,
            isolation: None,
        }
    }

    /// Run the command inside the view `policy` describes, started by `launcher`. If the view
    /// cannot be built, the policy's mode decides: refuse, or run degraded and say so.
    #[must_use]
    pub fn with_isolation(mut self, policy: IsolationPolicy, launcher: &Path) -> Self {
        self.isolation = Some(policy);
        self.launcher = Some(launcher.to_path_buf());
        self
    }

    /// Run the command under `limits`, applied by `launcher`. If the launcher cannot be used the
    /// command still runs, unlimited, and [`ExecOutcome::limits`] says so; a limit is never reported
    /// as applied when it was not.
    #[must_use]
    pub fn with_limits(mut self, limits: ResourceLimits, launcher: &Path) -> Self {
        self.limits = limits;
        self.launcher = Some(launcher.to_path_buf());
        self
    }

    #[must_use]
    pub fn with_timeout(mut self, millis: u64) -> Self {
        self.timeout_ms = millis;
        self
    }

    #[must_use]
    pub fn with_output_limit(mut self, bytes: u64) -> Self {
        self.output_limit = bytes;
        self
    }

    #[must_use]
    pub fn with_env(mut self, key: &str, value: &str) -> Self {
        self.env.push((key.to_string(), value.to_string()));
        self
    }

    #[must_use]
    pub fn with_env_allowlist(mut self, names: Vec<String>) -> Self {
        self.env_allowlist = Some(names);
        self
    }
}

/// The outcome of a process that was launched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecStatus {
    /// The process ended on its own. A nonzero code is still `Completed`: it is an observation.
    Completed,
    /// The process never started.
    LaunchFailed(String),
    /// The deadline passed and the process was killed.
    Timeout,
    /// The caller's cancellation flag was set and the process was killed.
    Cancelled,
}

/// One captured stream, with a count and a digest of everything read. Of a stream longer than the limit the
/// text has the beginning and the end, half of the limit each, and a line between them that says how much is
/// missing: a test runner says what failed last, a compiler first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Captured {
    pub text: String,
    pub bytes: u64,
    pub sha256: String,
    pub truncated: bool,
}

impl Captured {
    #[must_use]
    pub fn empty() -> Self {
        Self {
            text: String::new(),
            bytes: 0,
            sha256: aporia_store::digest::sha256_hex(b""),
            truncated: false,
        }
    }
}

/// What happened to one command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecOutcome {
    pub status: ExecStatus,
    /// The exit status, when the process ended by exiting. `None` when it was killed by a signal
    /// (see [`ExecOutcome::signal`]), was stopped by the sandbox, or never started.
    pub exit_code: Option<i32>,
    /// The signal that ended the process, on platforms that report one (Unix). A segmentation
    /// fault, an out-of-memory kill and `kill -9` end up here, not in `exit_code`.
    pub signal: Option<i32>,
    pub duration_ms: u64,
    pub stdout: Captured,
    pub stderr: Captured,
    /// Both pipes reached EOF before the drain grace ended.
    pub output_complete: bool,
    /// Which resource limits were requested for the command and whether they were applied.
    pub limits: LimitReport,
    /// What view the command ran in, as the launcher measured it from inside.
    pub isolation: IsolationReport,
}

struct CaptureState {
    head: Vec<u8>,
    tail: VecDeque<u8>,
    bytes: u64,
    hasher: Sha256,
    done: bool,
}

impl CaptureState {
    fn new() -> Self {
        Self {
            head: Vec::new(),
            tail: VecDeque::new(),
            bytes: 0,
            hasher: Sha256::new(),
            done: false,
        }
    }

    fn push(&mut self, read: &[u8], limit: u64) {
        self.bytes = self.bytes.saturating_add(read.len() as u64);
        self.hasher.update(read);
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let end = limit / 2;
        let room = (limit - end)
            .saturating_sub(self.head.len())
            .min(read.len());
        self.head.extend_from_slice(&read[..room]);
        self.tail.extend(&read[room..]);
        let over = self.tail.len().saturating_sub(end);
        self.tail.drain(..over);
    }

    /// The text that was kept, and how many bytes were not.
    fn text(&self) -> (String, u64) {
        let kept = (self.head.len() + self.tail.len()) as u64;
        let tail: Vec<u8> = self.tail.iter().copied().collect();
        let missing = self.bytes - kept;
        if missing == 0 {
            let whole = [self.head.as_slice(), &tail].concat();
            return (String::from_utf8_lossy(&whole).into_owned(), 0);
        }
        // The cuts are made at a byte, so a character split by one is dropped instead of shown as damage.
        let head = match std::str::from_utf8(&self.head) {
            Err(error) if error.error_len().is_none() => &self.head[..error.valid_up_to()],
            _ => &self.head,
        };
        let start = tail
            .iter()
            .take(3)
            .take_while(|byte| *byte & 0xC0 == 0x80)
            .count();
        (
            format!(
                "{}\n[{missing} bytes of output not kept]\n{}",
                String::from_utf8_lossy(head),
                String::from_utf8_lossy(&tail[start..])
            ),
            missing,
        )
    }
}

/// The variables a project program may inherit when the host gives it an allowlist: enough to find
/// programs, name a temporary directory and format text, and nothing else. Every execution path in
/// the agent uses this list, so "what does a command see?" has one answer.
///
/// `HOME` is on it on purpose and that is a decision, not an oversight: toolchains (`rustup`/`cargo`,
/// `npm`, `pip`, `git`) look for their configuration and caches there, and a command that cannot find
/// them fails for reasons that have nothing to do with the project. The cost is that an approved
/// interpreter can read the user's home directory; see "The sandbox, honestly" in
/// `documentation/agent-workbench.md`. A caller that wants an empty home sets `HOME` itself with
/// [`ExecSpec::with_env`], which overrides the inherited value.
#[must_use]
pub fn minimal_environment() -> Vec<String> {
    let mut names: Vec<String> = [
        "PATH",
        "HOME",
        "LANG",
        "LC_ALL",
        "TMPDIR",
        "TEMP",
        "TMP",
        "SYSTEMROOT",
        "COMSPEC",
    ]
    .iter()
    .map(|name| (*name).to_string())
    .collect();
    names.extend(
        platform_environment()
            .iter()
            .map(|name| (*name).to_string()),
    );
    names
}

/// Variables a platform's native toolchain cannot be found without, and nothing else.
///
/// On Windows that is `ProgramData`, and it was measured rather than guessed (#118). `rustc` locates
/// the MSVC linker by asking Visual Studio's own registry of installed instances, which lives under
/// `%ProgramData%`. Without the variable the lookup fails silently, `rustc` falls back to the first
/// `link.exe` on `PATH`, and on a machine with Git for Windows that is Git's coreutils `link`
/// (`link: extra operand ...`). A real link step was run under an empty environment plus the
/// allowlist: it failed. Adding only `ProgramData` made it link; adding `ProgramFiles(x86)` alone, or
/// the `VCINSTALLDIR`/`WindowsSdkDir`/`LIB`/`INCLUDE` family alone, did not. The value is a
/// machine-wide directory name (`C:\ProgramData`), not a user's data and not a credential, which is
/// why this variable is on the list and `USERPROFILE`, `APPDATA` and the rest are not.
#[must_use]
pub const fn platform_environment() -> &'static [&'static str] {
    if cfg!(windows) { &["ProgramData"] } else { &[] }
}

/// A name that is treated as a credential and is not inherited by a sandboxed command.
///
/// This is a name policy, not a security boundary: a secret under another name is still inherited.
/// The name is read as words (`MONKEY_PATCH` and `KEYBOARD_LAYOUT` are not credentials, and
/// `OPENAI_API_KEY`, `GITHUB_TOKEN`, `DB_PASSWORD`, `SENTRY_DSN` and `npm_config_//host/:_authToken`
/// are), plus a list of well-known names that carry a credential without saying so
/// (`DATABASE_URL`, `KUBECONFIG`, `PGPASSFILE`, ...) and the vendor prefixes below.
#[must_use]
pub fn is_sensitive_env(name: &str) -> bool {
    // Whole words that make a name sensitive.
    const WORDS: [&str; 11] = [
        "KEY",
        "KEYS",
        "TOKEN",
        "TOKENS",
        "SECRET",
        "SECRETS",
        "PASSWORD",
        "PASSWD",
        "CREDENTIAL",
        "CREDENTIALS",
        "DSN",
    ];
    // Words people run together (`APIKEY`, `GITHUBTOKEN`), so the word has to *end* the token.
    const SUFFIXES: [&str; 11] = [
        "TOKEN",
        "SECRET",
        "PASSWORD",
        "PASSWD",
        "PASSPHRASE",
        "CREDENTIAL",
        "CREDENTIALS",
        "APIKEY",
        "ACCESSKEY",
        "PRIVATEKEY",
        "SECRETKEY",
    ];
    // Names that carry a credential (a connection string with a password, a path to one) without
    // the name saying so.
    const KNOWN: [&str; 12] = [
        "DATABASE_URL",
        "REDIS_URL",
        "MONGODB_URI",
        "MONGO_URL",
        "AMQP_URL",
        "PGPASSFILE",
        "PGSERVICEFILE",
        "KUBECONFIG",
        "NETRC",
        "DOCKER_CONFIG",
        "SSH_ASKPASS",
        "SSH_AUTH_SOCK",
    ];
    // `GIT_CONFIG_*` is one family: `GIT_CONFIG_KEY_n` is a credential-shaped name, and git treats a
    // `GIT_CONFIG_COUNT` whose keys are missing as a fatal error, so the family is dropped as a unit
    // (its values may carry credential helpers and token-bearing URL rewrites in any case).
    const PREFIXES: [&str; 9] = [
        "GIT_CONFIG_",
        "OPENAI_",
        "ANTHROPIC_",
        "AWS_",
        "AZURE_",
        "GOOGLE_",
        "GITHUB_",
        "GH_",
        "HF_",
    ];
    let upper = name.to_ascii_uppercase();
    if PREFIXES.iter().any(|prefix| upper.starts_with(prefix))
        || KNOWN.iter().any(|known| upper.ends_with(known))
    {
        return true;
    }
    upper
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .any(|token| {
            WORDS.contains(&token) || SUFFIXES.iter().any(|suffix| token.ends_with(suffix))
        })
}

fn retained_environment<I>(vars: I) -> Vec<(String, String)>
where
    I: IntoIterator<Item = (String, String)>,
{
    vars.into_iter()
        .filter(|(name, _)| !is_sensitive_env(name))
        .collect()
}

/// What the child inherits: with an allowlist, only those names (minus credential-shaped ones,
/// which are refused even if listed); without one, the name-policy scrub the first slice uses.
fn inherited_environment<I>(vars: I, allowlist: Option<&[String]>) -> Vec<(String, String)>
where
    I: IntoIterator<Item = (String, String)>,
{
    match allowlist {
        None => retained_environment(vars),
        Some(list) => vars
            .into_iter()
            .filter(|(name, _)| {
                !is_sensitive_env(name) && list.iter().any(|allowed| env_name_eq(allowed, name))
            })
            .collect(),
    }
}

fn env_name_eq(left: &str, right: &str) -> bool {
    if cfg!(windows) {
        left.eq_ignore_ascii_case(right)
    } else {
        left == right
    }
}

fn drain(mut reader: impl Read + Send + 'static, limit: u64, state: Arc<Mutex<CaptureState>>) {
    // One thread per pipe: `read` has no timeout and a programme that waits is a normal thing.
    thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
                    state.push(&buffer[..read], limit);
                }
            }
        }
        state.lock().unwrap_or_else(PoisonError::into_inner).done = true;
    });
}

fn snapshot(state: &Arc<Mutex<CaptureState>>) -> (Captured, bool) {
    let state = state.lock().unwrap_or_else(PoisonError::into_inner);
    let digest = state.hasher.clone().finish();
    let mut sha256 = String::with_capacity(64);
    for byte in digest {
        let _ = write!(sha256, "{byte:02x}");
    }
    let (text, missing) = state.text();
    (
        Captured {
            text,
            bytes: state.bytes,
            sha256,
            truncated: missing > 0,
        },
        state.done,
    )
}

impl crate::copy::Sandbox {
    /// Run one command. The source of the workspace is never involved; `cwd` is the copy.
    pub fn exec(&self, spec: &ExecSpec) -> ExecOutcome {
        exec_in(self.root(), spec)
    }
}

/// Run one command in `directory`, with the same scrubbed environment, deadline and bounded
/// capture. The sandbox uses this with its own root; the agent's read-only source-context tool
/// uses it with the source directory and a fixed, host-built argv. The caller owns the decision
/// that the directory and command are permitted -- this function only enforces the process
/// limits, not the permission.
#[must_use]
pub fn exec_in(directory: &Path, spec: &ExecSpec) -> ExecOutcome {
    exec_in_with_cancel(directory, spec, None)
}

/// The same execution with a cancellation flag. When the flag is set, the child and the process
/// group it leads are killed and the outcome says `Cancelled`. A descendant that started its own
/// session or group is not reached by that, which is why draining keeps its own deadline; inside an
/// isolated view the PID namespace ends such a descendant too.
#[must_use]
#[allow(clippy::too_many_lines)] // one linear sequence: plan, spawn, wait, read what the launcher said
pub fn exec_in_with_cancel(
    directory: &Path,
    spec: &ExecSpec,
    cancel: Option<&AtomicBool>,
) -> ExecOutcome {
    let started = Instant::now();
    if spec.argv.is_empty() {
        return failure(
            "the command line is empty".to_string(),
            started,
            true,
            LimitReport::unlimited(),
        );
    }
    let plan = match plan_command(directory, spec) {
        Ok(plan) => plan,
        Err(refusal) => {
            let mut outcome = failure(refusal.reason, started, true, refusal.limits);
            outcome.isolation = refusal.isolation;
            return outcome;
        }
    };
    let Plan {
        argv,
        mut limits,
        isolated,
        isolation,
    } = plan;
    let (mut child, tree) = match spawn(directory, spec, &argv, isolated.as_ref()) {
        Ok(started) => started,
        Err(reason) => {
            let mut outcome = failure(reason, started, true, limits);
            outcome.isolation = isolation;
            return outcome;
        }
    };
    let spawned = Instant::now();

    let stdout_state = Arc::new(Mutex::new(CaptureState::new()));
    let stderr_state = Arc::new(Mutex::new(CaptureState::new()));
    if let Some(pipe) = child.stdout.take() {
        drain(pipe, spec.output_limit, Arc::clone(&stdout_state));
    }
    if let Some(pipe) = child.stderr.take() {
        drain(pipe, spec.output_limit, Arc::clone(&stderr_state));
    }

    // The deadline starts when the process exists. Starting it before `spawn` meant a machine
    // whose first launch is delayed by a policy verdict could report a 5-second child as having
    // no timeout at all, because the launch itself had already spent the budget.
    let deadline = spawned + Duration::from_millis(spec.timeout_ms.max(1));
    let ended = wait_for(&mut child, &tree, deadline, cancel);
    let (exit_status, status) = match ended {
        WaitEnd::Exited(status) => (Some(status), ExecStatus::Completed),
        WaitEnd::TimedOut => (None, ExecStatus::Timeout),
        WaitEnd::Cancelled => (None, ExecStatus::Cancelled),
        WaitEnd::Failed(reason) => {
            let mut outcome = failure(reason, started, false, limits);
            outcome.isolation = isolation;
            return outcome;
        }
    };
    let (stdout, stderr, complete) = finish_capture(&stdout_state, &stderr_state);
    let exit_code = exit_status.and_then(|status| status.code());

    // On macOS it is `sandbox-exec` that starts the command, and it has its own way of saying that it could not.
    if cfg!(target_os = "macos")
        && isolated.is_some()
        && let Some(reason) = seatbelt_could_not_start(&spec.argv[0], exit_code, &stderr.text)
    {
        let not_applied = LimitReport::not_applied(&spec.limits, reason.clone());
        let mut outcome = failure(reason, started, complete, not_applied);
        outcome.isolation = measured_report(isolated.as_ref(), isolation);
        return outcome;
    }

    // The launcher reports that it could not apply a limit, build the view, or start the command, in
    // its own words and with a status of its own. Believe that only when it is the launcher speaking.
    let launched_through_launcher = limits.applied || isolated.is_some();
    if launched_through_launcher
        && matches!(exit_code, Some(code) if code == LAUNCHER_FAILURE || code == 127)
        && stderr.text.starts_with(LAUNCHER_PREFIX)
    {
        let reason = stderr.text[LAUNCHER_PREFIX.len()..].trim().to_string();
        if let Some(isolated) = &isolated
            && exit_code == Some(LAUNCHER_FAILURE)
        {
            // Nothing of the command has run: the launcher builds the view and checks it before it
            // starts anything. What happens next is the caller's recorded decision, not a default.
            let policy = spec
                .isolation
                .as_ref()
                .expect("an isolated plan has a policy");
            return match policy.mode {
                // A host allow-list is a restriction the person asked for: where it cannot be built, the
                // command is refused even when degraded runs are allowed, because the degraded run has the
                // host's whole network.
                IsolationMode::Enforce => {
                    let mut outcome = failure(
                        format!(
                            "the isolated view could not be built ({reason}); the command was not run"
                        ),
                        started,
                        complete,
                        LimitReport::not_applied(&spec.limits, "the command was not started"),
                    );
                    outcome.isolation = IsolationReport::refused(&reason);
                    outcome
                }
                IsolationMode::AllowDegraded if policy.network_filter.is_none() => {
                    let mut degraded = spec.clone();
                    degraded.isolation = None;
                    let mut outcome = exec_in_with_cancel(directory, &degraded, cancel);
                    outcome.isolation = IsolationReport::degraded(&reason);
                    let _ = isolated;
                    outcome
                }
                IsolationMode::AllowDegraded => {
                    let mut outcome = failure(
                        format!(
                            "the isolated view could not be built ({reason}); the command was not run, and a host allow-list is never degraded to the host's whole network"
                        ),
                        started,
                        complete,
                        LimitReport::not_applied(&spec.limits, "the command was not started"),
                    );
                    outcome.isolation = IsolationReport::refused(&reason);
                    outcome
                }
            };
        }
        if exit_code == Some(LAUNCHER_FAILURE) {
            // The launcher refused before it ran anything, so nothing has happened that a second
            // attempt could repeat. A platform that rejects one limit must not make every command
            // unusable: run it without limits, and let the record say that and why.
            let mut unlimited = spec.clone();
            unlimited.limits = ResourceLimits::none();
            unlimited.launcher = None;
            let mut outcome = exec_in_with_cancel(directory, &unlimited, cancel);
            outcome.limits = LimitReport::not_applied(
                &spec.limits,
                format!(
                    "the launcher could not apply a limit ({reason}); the command ran without limits"
                ),
            );
            return outcome;
        }
        limits = LimitReport::not_applied(&spec.limits, reason.clone());
        let mut outcome = failure(reason, started, complete, limits);
        outcome.isolation = measured_report(isolated.as_ref(), isolation);
        return outcome;
    }

    tree.describe_into(&mut limits, &spec.limits);
    ExecOutcome {
        status,
        exit_code,
        signal: exit_status.and_then(terminating_signal),
        duration_ms: elapsed(started),
        stdout,
        stderr,
        output_complete: complete,
        limits,
        isolation: measured_report(isolated.as_ref(), isolation),
    }
}

/// What a command run through the launcher with isolation is to be told it ran in: the facts the
/// launcher wrote when the view was finished. A command whose launcher never wrote them (killed
/// while building the view) is not reported as enforced.
fn measured_report(isolated: Option<&Isolated>, fallback: IsolationReport) -> IsolationReport {
    let Some(isolated) = isolated else {
        return fallback;
    };
    let Ok(text) = std::fs::read_to_string(&isolated.report) else {
        return IsolationReport::refused(
            "the launcher ended before it had measured the view, so nothing is claimed about it",
        );
    };
    let measured: Vec<(String, String)> = text
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    if measured.is_empty() {
        return IsolationReport::refused("the launcher wrote an empty report");
    }
    let mut measured = measured;
    cgroup_facts(&isolated.cgroup, &mut measured);
    #[cfg(unix)]
    if let Some(proxy) = &isolated.proxy {
        proxy_facts(proxy, &mut measured);
    }
    IsolationReport::enforced(measured, isolated.network)
}

/// Why `sandbox-exec` did not start `program`, if that is what `stderr` says: it then ends with status 71 and
/// a line about its own `execvp`. Without this, a program that does not exist would count as one that ran.
fn seatbelt_could_not_start(program: &str, code: Option<i32>, stderr: &str) -> Option<String> {
    let reason = stderr
        .strip_prefix(&format!("sandbox-exec: execvp() of '{program}' failed:"))
        .filter(|_| code == Some(71))?;
    let reason = reason.lines().next().unwrap_or("").trim();
    Some(format!("cannot start `{program}`: {reason}"))
}

/// What the filtering proxy decided for this command, as facts the report keeps next to the ones the
/// launcher measured: the rules, how many connections were allowed and denied, and the hosts denied.
#[cfg(unix)]
fn proxy_facts(proxy: &ProxyHandle, measured: &mut Vec<(String, String)>) {
    use crate::netproxy::Verdict;
    // The command has ended, so its tunnels are closing; give the last of them a moment to record.
    proxy.settle(Duration::from_secs(1));
    let summary = proxy.summary();
    measured.push(("net_filter_hosts".to_string(), proxy.rules().join(",")));
    if let Some(via) = proxy.upstream_address() {
        measured.push(("net_filter_via".to_string(), via));
    }
    if proxy.allows_private_addresses() {
        measured.push((
            "net_filter_private_addresses".to_string(),
            "allowed".to_string(),
        ));
    }
    measured.push((
        "net_filter_allowed".to_string(),
        summary.allowed.to_string(),
    ));
    measured.push(("net_filter_denied".to_string(), summary.denied.to_string()));
    measured.push(("net_filter_sent".to_string(), summary.sent.to_string()));
    measured.push((
        "net_filter_received".to_string(),
        summary.received.to_string(),
    ));
    let mut denied: Vec<String> = Vec::new();
    for event in &summary.events {
        if matches!(event.verdict, Verdict::Denied(_)) {
            let name = if event.port == 0 {
                event.host.clone()
            } else {
                format!("{}:{}", event.host, event.port)
            };
            if !denied.contains(&name) {
                denied.push(name);
            }
        }
    }
    if !denied.is_empty() {
        measured.push(("net_filter_denied_hosts".to_string(), denied.join(",")));
    }
    if summary.truncated {
        measured.push((
            "net_filter_events_truncated".to_string(),
            "true".to_string(),
        ));
    }
}

/// The most tasks a command's tree may hold when a cgroup bounds it.
const MAX_TREE_TASKS: u64 = 4096;

/// What the cgroup did, from its own files and from the view's own `/proc/self/cgroup`: a cgroup is
/// reported `enforced` only if the command was measured inside it and the kernel's counters were read.
fn cgroup_facts(cgroup: &Result<Cgroup, String>, measured: &mut Vec<(String, String)>) {
    let fact = |measured: &mut Vec<(String, String)>, key: &str, value: String| {
        measured.push((key.to_string(), value));
    };
    match cgroup {
        Err(reason) => fact(measured, "cgroup_status", format!("unsupported: {reason}")),
        Ok(cgroup) => {
            let member = measured
                .iter()
                .find(|(key, _)| key == "cgroup_membership")
                .map(|(_, value)| value.clone())
                .unwrap_or_default();
            if !member.ends_with(cgroup.leaf()) {
                fact(
                    measured,
                    "cgroup_status",
                    format!(
                        "unsupported: the command was measured in `{member}`, not in {}",
                        cgroup.leaf()
                    ),
                );
                return;
            }
            let back = cgroup.readback();
            fact(measured, "cgroup_status", "enforced".to_string());
            fact(measured, "cgroup_path", cgroup.path().display().to_string());
            fact(measured, "cgroup_memory_max", back.memory_max);
            fact(measured, "cgroup_pids_max", back.pids_max);
            fact(measured, "cgroup_oom_kills", back.oom_kills.to_string());
            fact(
                measured,
                "cgroup_pids_limit_hits",
                back.pids_limit_hits.to_string(),
            );
            fact(measured, "cgroup_memory_peak", back.memory_peak);
        }
    }
}

/// One command's private directory for the launcher: the new root is built in it and the report is
/// written to it. It is outside every exposure, so the command never sees it, and it is removed when
/// the command's outcome has been read.
#[derive(Debug)]
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn create(parent: &Path) -> Result<Self, String> {
        use std::sync::atomic::AtomicU64;
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = parent.join(format!(
            "exec-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path)
            .map_err(|error| format!("cannot create {}: {error}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The host half of per-host network filtering. Only Unix has one (it is a Unix socket, and only Linux
/// builds a view that can use it); elsewhere a policy that asks for a filter is refused before a plan is
/// made, so this is never constructed.
#[cfg(unix)]
type ProxyHandle = crate::netproxy::FilterProxy;
#[cfg(not(unix))]
#[derive(Debug)]
struct ProxyHandle;

/// What a command is run with when the launcher builds a view for it.
#[derive(Debug)]
struct Isolated {
    network: NetworkAccess,
    report: PathBuf,
    env: Vec<(String, String)>,
    /// The cgroup that bounds the command's whole process tree, or why there is none.
    cgroup: Result<Cgroup, String>,
    /// Where the command's `HOME` and temporary directory are: fixed paths inside a Linux view, host
    /// directories the Seatbelt profile makes writable on macOS.
    home: String,
    tmp: String,
    /// The filtering proxy, when the policy grants named hosts only. Dropped with the plan, after the
    /// report has been read from it.
    #[cfg_attr(not(unix), allow(dead_code))]
    // only Unix has a proxy; read when the report is made
    proxy: Option<ProxyHandle>,
    /// The Windows container and the access granted to it. Declared before the scratch directory so
    /// that the grants are revoked, and the profile deleted, before the directory they name goes.
    #[cfg(windows)]
    _view: Option<WindowsView>,
    // Held so the directory outlives the command and is removed after the report is read.
    _scratch: ScratchDir,
}

/// What the Windows view holds while its command runs: the access it granted, and the container it
/// granted it to. Fields drop in order, so the grants are revoked before the profile is deleted.
#[cfg(windows)]
#[derive(Debug)]
struct WindowsView {
    _grants: Vec<aporia_hardening::appcontainer::Grant>,
    _container: aporia_hardening::appcontainer::Container,
    // Last: the journal is removed only after everything it lists has been revoked.
    _journal: crate::appcontainer::journal::Journal,
}

/// The command line to run, and what is known about its limits and its view.
struct Plan {
    argv: Vec<String>,
    limits: LimitReport,
    isolated: Option<Isolated>,
    isolation: IsolationReport,
}

/// The cgroup that bounds the command's whole process tree, or why there is none.
fn tree_cgroup(spec: &ExecSpec) -> Result<Cgroup, String> {
    if spec.limits.memory_bytes.is_none() && spec.limits.tasks.is_none() {
        Err(
            "no memory or task limit was requested, so there is nothing for a cgroup to bound"
                .to_string(),
        )
    } else {
        Cgroup::create(CgroupLimits {
            memory_bytes: spec.limits.memory_bytes,
            // A tree needs far fewer tasks than a host-wide process count plus a margin.
            tasks: spec.limits.tasks.map(|tasks| tasks.min(MAX_TREE_TASKS)),
        })
    }
}

/// Start the host half of the network filter, when the policy has one. A filter that cannot start is a
/// refusal: the command would otherwise run with less network than it was promised and no way to say so.
#[cfg(unix)]
fn start_filter(
    spec: &ExecSpec,
    policy: &IsolationPolicy,
    scratch: &Path,
) -> Result<Option<ProxyHandle>, Box<Refusal>> {
    let Some(filter) = &policy.network_filter else {
        return Ok(None);
    };
    crate::netproxy::FilterProxy::start(filter.clone(), &scratch.join("net.sock"))
        .map(Some)
        .map_err(|reason| {
            Box::new(Refusal {
                reason: format!("the network filter could not start: {reason}"),
                limits: LimitReport::not_applied(&spec.limits, "the command was not started"),
                isolation: IsolationReport::refused(&reason),
            })
        })
}

#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // the same signature as the Unix one, which can fail
fn start_filter(
    _spec: &ExecSpec,
    _policy: &IsolationPolicy,
    _scratch: &Path,
) -> Result<Option<ProxyHandle>, Box<Refusal>> {
    Ok(None)
}

/// What `NO_PROXY` is set to: a name no host has (`.invalid` is reserved, RFC 6761), so that nothing is
/// exempt from the proxy. It is not empty because an empty entry matches every host in npm's agent, which
/// then skips the proxy for all of them and fails to resolve a name the view has no resolver for (found by
/// running `npm view` through the allow-list). A value inherited from the host would exempt names the
/// host's own proxy handles directly, so it is replaced.
const NO_PROXY_NOTHING: &str = "aporia.invalid";

/// The variables that point a program at the relay inside the view. Nothing is exempt from the proxy,
/// and a program that ignores all of these has no network at all.
fn proxy_environment(port: u16) -> Vec<(String, String)> {
    let url = format!("http://127.0.0.1:{port}");
    let mut vars = Vec::new();
    for name in [
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
        "ALL_PROXY",
        "all_proxy",
    ] {
        vars.push((name.to_string(), url.clone()));
    }
    for name in ["NO_PROXY", "no_proxy"] {
        vars.push((name.to_string(), NO_PROXY_NOTHING.to_string()));
    }
    // Tools that read a proxy from their own configuration files prefer that to `HTTPS_PROXY` (a global
    // `npmrc` that names the host's proxy did, found by the first run of `npm view` here), and their
    // environment variables outrank those files: so the three whose config is most often set.
    for name in [
        "npm_config_proxy",
        "npm_config_https_proxy",
        "CARGO_HTTP_PROXY",
        "PIP_PROXY",
    ] {
        vars.push((name.to_string(), url.clone()));
    }
    vars.push((
        "npm_config_noproxy".to_string(),
        NO_PROXY_NOTHING.to_string(),
    ));
    vars
}

#[cfg(unix)]
fn proxy_socket(proxy: Option<&ProxyHandle>) -> Option<&Path> {
    proxy.map(crate::netproxy::FilterProxy::socket)
}

#[cfg(not(unix))]
fn proxy_socket(_proxy: Option<&ProxyHandle>) -> Option<&Path> {
    None
}

/// A command that will not be run, and what to say about why.
struct Refusal {
    reason: String,
    limits: LimitReport,
    isolation: IsolationReport,
}

/// What to do with a command whose view cannot be built, before it is launched: refuse it, or by the
/// caller's recorded permission run it degraded. A requested host allow-list is never degraded (the
/// degraded run has the host's whole network).
fn unavailable(
    spec: &ExecSpec,
    policy: &IsolationPolicy,
    reason: &str,
) -> Result<Plan, Box<Refusal>> {
    match policy.mode {
        IsolationMode::Enforce => Err(Box::new(Refusal {
            reason: format!(
                "isolation is required and cannot be enforced ({reason}); the command was not run"
            ),
            limits: LimitReport::not_applied(&spec.limits, "the command was not started"),
            isolation: IsolationReport::refused(reason),
        })),
        IsolationMode::AllowDegraded if policy.network_filter.is_none() => {
            let (argv, limits) = effective_command(spec);
            Ok(Plan {
                argv,
                limits,
                isolated: None,
                isolation: IsolationReport::degraded(reason),
            })
        }
        // See above: never the whole network for a command that was to have named hosts.
        IsolationMode::AllowDegraded => Err(Box::new(Refusal {
            reason: format!(
                "a host allow-list cannot be enforced here ({reason}); the command was not run, and a host allow-list is never degraded to the host's whole network"
            ),
            limits: LimitReport::not_applied(&spec.limits, "the command was not started"),
            isolation: IsolationReport::refused(reason),
        })),
    }
}

fn plan_command(directory: &Path, spec: &ExecSpec) -> Result<Plan, Box<Refusal>> {
    let Some(policy) = &spec.isolation else {
        let (argv, limits) = effective_command(spec);
        return Ok(Plan {
            argv,
            limits,
            isolated: None,
            isolation: IsolationReport::not_requested(),
        });
    };
    let mut reason = isolation_unavailable(directory, spec, policy);
    let mut seatbelt = None;
    if reason.is_none() && cfg!(target_os = "macos") {
        match plan_seatbelt(directory, spec, policy) {
            Ok(plan) => seatbelt = Some(plan),
            Err(why) => reason = Some(why),
        }
    }
    if reason.is_none() && cfg!(windows) {
        match plan_windows_view(directory, spec, policy) {
            Ok(plan) => seatbelt = Some(plan),
            Err(why) => reason = Some(why),
        }
    }
    if let Some(reason) = reason {
        return unavailable(spec, policy, &reason);
    }
    if let Some(plan) = seatbelt {
        return Ok(plan);
    }
    let launcher = spec
        .launcher
        .as_deref()
        .expect("isolation_unavailable checked the launcher");
    let scratch = ScratchDir::create(&policy.scratch).map_err(|reason| {
        Box::new(Refusal {
            reason: reason.clone(),
            limits: LimitReport::not_applied(&spec.limits, "the command was not started"),
            isolation: IsolationReport::refused(&reason),
        })
    })?;
    let report = scratch.0.join("report");
    let cgroup = tree_cgroup(spec);
    let proxy = start_filter(spec, policy, &scratch.0)?;
    let mut env = policy.env.clone();
    if policy.network_filter.is_some() {
        env.extend(proxy_environment(crate::netfilter::RELAY_PORT));
    }
    let request = IsolationRequest {
        policy,
        cwd: directory,
        scratch: &scratch.0,
        report: &report,
        cgroup: cgroup.as_ref().ok(),
        net_proxy: proxy_socket(proxy.as_ref()),
    };
    let argv = launcher_argv(launcher, &spec.limits, Some(&request), &spec.argv);
    let limits = if spec.limits.any() {
        LimitReport::applied(&spec.limits)
    } else {
        LimitReport::unlimited()
    };
    Ok(Plan {
        argv,
        limits,
        isolated: Some(Isolated {
            network: policy.network,
            report,
            env,
            cgroup,
            home: SANDBOX_HOME.to_string(),
            tmp: SANDBOX_TMP.to_string(),
            proxy,
            #[cfg(windows)]
            _view: None,
            _scratch: scratch,
        }),
        isolation: IsolationReport::refused("the command did not start"),
    })
}

/// The macOS view: a Seatbelt profile for this command, probed before the command is allowed to run.
/// Everything that can go wrong is an `Err` the caller turns into a refusal or, by permission, a
/// degraded run: a missing `sandbox-exec`, a profile the system rejects, a probe that found a hole.
#[allow(clippy::too_many_lines)] // one linear sequence: profile, probe, argv
fn plan_seatbelt(
    directory: &Path,
    spec: &ExecSpec,
    policy: &IsolationPolicy,
) -> Result<Plan, String> {
    const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";
    if !Path::new(SANDBOX_EXEC).exists() {
        return Err(format!("{SANDBOX_EXEC} is not present on this macOS"));
    }
    let launcher = spec
        .launcher
        .as_deref()
        .expect("isolation_unavailable checked the launcher");
    let scratch = ScratchDir::create(&policy.scratch)?;
    let tmp = scratch.0.join("tmp");
    let home = policy
        .home
        .clone()
        .unwrap_or_else(|| scratch.0.join("home"));
    for dir in [&tmp, &home] {
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    }
    let canary = scratch.0.join("canary");
    std::fs::write(&canary, b"outside the view")
        .map_err(|error| format!("cannot write the probe's canary: {error}"))?;
    let network = matches!(policy.network, NetworkAccess::Allowed);
    // With a host allow-list the command may connect to one loopback port, the filtering proxy's.
    let proxy = start_loopback_filter(policy)?;
    let proxy_port = proxy.as_ref().and_then(proxy_port_of);
    let mut env = policy.env.clone();
    if let Some(port) = proxy_port {
        env.extend(proxy_environment(port));
    }
    let mut read_write = policy.read_write.clone();
    read_write.extend([tmp.clone(), home.clone()]);
    let profile = crate::seatbelt::profile(&crate::seatbelt::Spec {
        read_only: policy.read_only.clone(),
        read_write,
        launcher: launcher.to_path_buf(),
        network,
        proxy_port,
    });
    let profile_path = scratch.0.join("profile.sb");
    std::fs::write(&profile_path, &profile)
        .map_err(|error| format!("cannot write the Seatbelt profile: {error}"))?;
    // The probe: the same profile, the launcher binary, what the command must not be able to do.
    let real_home = std::env::var("HOME").unwrap_or_else(|_| "/var/root".to_string());
    // A listener on the host's loopback, for the probe to be refused at. Held until the probe ends.
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|error| format!("cannot open the loopback probe listener: {error}"))?;
    let port = listener.local_addr().map_or(0, |address| address.port());
    let output = Command::new(SANDBOX_EXEC)
        .arg("-f")
        .arg(&profile_path)
        .arg(launcher)
        .arg(crate::limits::LAUNCHER_ARG)
        .arg("--seatbelt-probe")
        .arg(&canary)
        .arg(&real_home)
        .arg(directory)
        .arg(if network { "net" } else { "nonet" })
        .arg(port.to_string())
        .args(proxy_port.map(|port| port.to_string()))
        .env_clear()
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("cannot run {SANDBOX_EXEC}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "the Seatbelt profile could not be applied: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut measured: Vec<(String, String)> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    drop(listener);
    crate::seatbelt::verify(
        &measured,
        network,
        proxy_port.is_some(),
        policy.can_write(directory),
    )?;
    measured.push(("platform".to_string(), "macos".to_string()));
    measured.push(("seatbelt_status".to_string(), "enforced".to_string()));
    measured.push((
        "rlimits_applied".to_string(),
        spec.limits.entries_count().to_string(),
    ));
    let report = scratch.0.join("report");
    let text = measured
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&report, text).map_err(|error| format!("cannot write the report: {error}"))?;
    let mut inner = vec![
        SANDBOX_EXEC.to_string(),
        "-f".to_string(),
        profile_path.to_string_lossy().to_string(),
    ];
    inner.extend(spec.argv.iter().cloned());
    let argv = launcher_argv(launcher, &spec.limits, None, &inner);
    let limits = if spec.limits.any() {
        LimitReport::applied(&spec.limits)
    } else {
        LimitReport::unlimited()
    };
    Ok(Plan {
        argv,
        limits,
        isolated: Some(Isolated {
            network: policy.network,
            report,
            env,
            cgroup: Err("cgroups are a Linux mechanism".to_string()),
            home: home.to_string_lossy().to_string(),
            tmp: tmp.to_string_lossy().to_string(),
            proxy,
            #[cfg(windows)]
            _view: None,
            _scratch: scratch,
        }),
        isolation: IsolationReport::refused("the command did not start"),
    })
}

/// The macOS half of the network filter: the proxy listens on a loopback port instead of a socket the
/// view could not reach.
#[cfg(unix)]
fn start_loopback_filter(policy: &IsolationPolicy) -> Result<Option<ProxyHandle>, String> {
    policy
        .network_filter
        .as_ref()
        .map(|filter| crate::netproxy::FilterProxy::start_loopback(filter.clone()))
        .transpose()
        .map_err(|reason| format!("the network filter could not start: {reason}"))
}

#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)] // the same signature as the Unix one, which can fail
fn start_loopback_filter(_policy: &IsolationPolicy) -> Result<Option<ProxyHandle>, String> {
    Ok(None)
}

#[cfg(unix)]
fn proxy_port_of(proxy: &ProxyHandle) -> Option<u16> {
    proxy.port()
}

#[cfg(not(unix))]
fn proxy_port_of(_proxy: &ProxyHandle) -> Option<u16> {
    None
}

/// Whether the Windows view is built for this request. Measured on a Windows runner: a program that
/// opens the NUL device for a child's standard input, as cargo does when it starts rustc, is refused
/// inside an `AppContainer` ("Access is denied"). Until the toolchains work under it, a caller who has said
/// degraded is acceptable gets the command unboxed, as before, and the record says so and why; the
/// strict default builds the container.
fn plan_windows_view(
    directory: &Path,
    spec: &ExecSpec,
    policy: &IsolationPolicy,
) -> Result<Plan, String> {
    if policy.mode == IsolationMode::AllowDegraded {
        return Err(
            "on Windows the AppContainer is used only in the strict mode, because toolchains that open the NUL device for a child (cargo starting rustc) are refused inside it"
                .to_string(),
        );
    }
    plan_appcontainer(directory, spec, policy)
}

/// The Windows view: an `AppContainer` that is granted exactly the exposures, probed from inside
/// before the command is allowed to run. Like the macOS view, everything that can go wrong is an
/// `Err` the caller turns into a refusal or, by permission, a degraded run.
#[cfg(windows)]
#[allow(clippy::too_many_lines)] // one linear sequence: container, grants, probe, argv
fn plan_appcontainer(
    directory: &Path,
    spec: &ExecSpec,
    policy: &IsolationPolicy,
) -> Result<Plan, String> {
    use aporia_hardening::appcontainer::{Access, Container, grant, make_inheritable};
    use std::sync::atomic::AtomicU64;
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let launcher = spec
        .launcher
        .as_deref()
        .expect("isolation_unavailable checked the launcher");
    let scratch = ScratchDir::create(&policy.scratch)?;
    let tmp = scratch.0.join("tmp");
    let home = policy
        .home
        .clone()
        .unwrap_or_else(|| scratch.0.join("home"));
    for dir in [&tmp, &home] {
        std::fs::create_dir_all(dir)
            .map_err(|error| format!("cannot create {}: {error}", dir.display()))?;
    }
    let canary = scratch.0.join("canary");
    std::fs::write(&canary, b"outside the view")
        .map_err(|error| format!("cannot write the probe's canary: {error}"))?;
    // A handle the host holds open and inheritable: a contained command must not receive it.
    let marker = format!("aporia-handle-{}", COUNTER.fetch_add(1, Ordering::Relaxed));
    let leak_path = scratch.0.join("leak");
    std::fs::write(&leak_path, marker.as_bytes())
        .map_err(|error| format!("cannot write the probe's handle file: {error}"))?;
    let leak = std::fs::File::open(&leak_path)
        .map_err(|error| format!("cannot open the probe's handle file: {error}"))?;
    make_inheritable(&leak)?;
    let handle = {
        use std::os::windows::io::AsRawHandle;
        leak.as_raw_handle() as usize
    };

    // Whatever a host that died mid-command left granted is revoked before this view adds its own.
    crate::appcontainer::journal::sweep();
    let container_name = format!(
        "aporia.{}.{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    );
    let container = Container::create(&container_name)?;
    let mut journal = crate::appcontainer::journal::Journal::create(
        std::process::id(),
        &container_name,
        container.sid(),
    )
    .map_err(|error| format!("cannot write the access journal: {error}"))?;
    let system = crate::exposure::readable_system_directories();
    let in_system = |path: &Path| system.iter().any(|dir| path.starts_with(dir));
    let mut grants = Vec::new();
    let mut wanted: Vec<(PathBuf, Access)> = Vec::new();
    for path in &policy.read_only {
        wanted.push((path.clone(), Access::Read));
    }
    for path in policy.read_write.iter().chain([&tmp, &home]) {
        if in_system(path) {
            return Err(format!(
                "{} is read-write in the view but inside a system directory, which is never granted",
                path.display()
            ));
        }
        wanted.push((path.clone(), Access::ReadWrite));
    }
    wanted.push((launcher.to_path_buf(), Access::Read));
    for (path, access) in wanted {
        if in_system(&path) || !path.exists() {
            continue;
        }
        journal
            .record(&path)
            .map_err(|error| format!("cannot write the access journal: {error}"))?;
        grants.push(grant(&path, container.sid(), access)?);
    }

    let network = matches!(policy.network, NetworkAccess::Allowed);
    let net_args: Vec<String> = if network {
        vec!["--net".to_string(), "allow".to_string()]
    } else {
        Vec::new()
    };
    let contained = |command: &[String]| {
        let mut line = vec![
            launcher.to_string_lossy().to_string(),
            crate::limits::LAUNCHER_ARG.to_string(),
            "--appcontainer".to_string(),
            "--sid".to_string(),
            container.sid().to_string(),
        ];
        line.extend(net_args.iter().cloned());
        line.extend([
            "--cwd".to_string(),
            directory.to_string_lossy().to_string(),
            "--".to_string(),
        ]);
        line.extend(command.iter().cloned());
        line
    };

    // The probe: the launcher itself, in the container, trying what the command must not be able to do.
    let real_home = std::env::var("USERPROFILE").unwrap_or_default();
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|error| format!("cannot open the loopback probe listener: {error}"))?;
    let port = listener.local_addr().map_or(0, |address| address.port());
    let run_contained_probe = |command: Vec<String>| -> Result<std::process::Output, String> {
        let probe = contained(&command);
        let mut process = Command::new(&probe[0]);
        process
            .args(&probe[1..])
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for name in ["SystemRoot", "windir"] {
            if let Some(value) = std::env::var_os(name) {
                process.env(name, value);
            }
        }
        for name in ["USERPROFILE", "LOCALAPPDATA", "APPDATA"] {
            process.env(name, &home);
        }
        output_within(process, Duration::from_secs(60))
            .map_err(|error| format!("cannot run the AppContainer probe: {error}"))
    };
    let launcher_text = launcher.to_string_lossy().to_string();
    let output = run_contained_probe(vec![
        launcher_text.clone(),
        crate::limits::LAUNCHER_ARG.to_string(),
        "--appcontainer-probe".to_string(),
        canary.to_string_lossy().to_string(),
        real_home,
        directory.to_string_lossy().to_string(),
        if network { "net" } else { "nonet" }.to_string(),
        port.to_string(),
    ])?;
    drop(listener);
    if !output.status.success() {
        return Err(format!(
            "the AppContainer could not be entered (exit {}): {} {}",
            output
                .status
                .code()
                .map_or("none".to_string(), |code| format!("{code} / {code:#x}")),
            String::from_utf8_lossy(&output.stderr).trim(),
            String::from_utf8_lossy(&output.stdout).trim()
        ));
    }
    // The handle check is a command of its own: if the launcher did not pass the handle on, using the
    // value kills the process with STATUS_INVALID_HANDLE, and that exit is the answer, not a failure.
    let handles = run_contained_probe(vec![
        launcher_text,
        crate::limits::LAUNCHER_ARG.to_string(),
        "--appcontainer-handle-probe".to_string(),
        handle.to_string(),
        marker,
    ])?;
    drop(leak);
    let handle_answer = {
        const STATUS_INVALID_HANDLE: i32 = -1_073_741_816;
        let text = String::from_utf8_lossy(&handles.stdout).into_owned();
        if text.contains("appcontainer_probe_handles=LEAKED") {
            "LEAKED"
        } else if text.contains("appcontainer_probe_handles=0")
            || handles.status.code() == Some(STATUS_INVALID_HANDLE)
        {
            "0"
        } else {
            "unmeasured"
        }
    };
    let mut measured: Vec<(String, String)> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim().to_string(), value.trim().to_string()))
        .collect();
    measured.push((
        "appcontainer_probe_handles".to_string(),
        handle_answer.to_string(),
    ));
    crate::appcontainer::verify(&measured, network, policy.can_write(directory))?;
    for (key, value) in [
        ("platform", "windows".to_string()),
        ("appcontainer_status", "enforced".to_string()),
        ("appcontainer_package_sid", container.sid().to_string()),
        ("appcontainer_grants", grants.len().to_string()),
        ("rlimits_applied", spec.limits.entries_count().to_string()),
    ] {
        measured.push((key.to_string(), value));
    }
    let report = scratch.0.join("report");
    let text = measured
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&report, text).map_err(|error| format!("cannot write the report: {error}"))?;
    let argv = contained(&spec.argv);
    let limits = if spec.limits.any() {
        LimitReport::not_applied(&spec.limits, "the job object was not read back")
    } else {
        LimitReport::unlimited()
    };
    Ok(Plan {
        argv,
        limits,
        isolated: Some(Isolated {
            network: policy.network,
            report,
            env: policy.env.clone(),
            cgroup: Err("cgroups are a Linux mechanism".to_string()),
            home: home.to_string_lossy().to_string(),
            tmp: tmp.to_string_lossy().to_string(),
            proxy: None,
            _view: Some(WindowsView {
                _grants: grants,
                _container: container,
                _journal: journal,
            }),
            _scratch: scratch,
        }),
        isolation: IsolationReport::refused("the command did not start"),
    })
}

#[cfg(not(windows))]
fn plan_appcontainer(
    _directory: &Path,
    _spec: &ExecSpec,
    _policy: &IsolationPolicy,
) -> Result<Plan, String> {
    Err("AppContainer is a Windows mechanism".to_string())
}

/// Run a command to completion, ending it if it takes longer than `limit`.
#[cfg(windows)]
fn output_within(mut command: Command, limit: Duration) -> std::io::Result<std::process::Output> {
    let mut child = command.spawn()?;
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            bytes
        })
    };
    let stdout = read(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let stderr = read(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let deadline = Instant::now() + limit;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!("it did not finish within {} seconds", limit.as_secs()),
            ));
        }
        thread::sleep(Duration::from_millis(20));
    };
    Ok(std::process::Output {
        status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

/// Why the launcher cannot even be asked to build this view, when that is known without trying.
/// Whether the *kernel* will allow it is only known by trying, and the launcher says so.
fn isolation_unavailable(
    directory: &Path,
    spec: &ExecSpec,
    policy: &IsolationPolicy,
) -> Option<String> {
    if !cfg!(any(target_os = "linux", target_os = "macos", windows)) {
        return Some(format!(
            "filesystem and network isolation is implemented on Linux (namespaces, Landlock, seccomp), macOS (Seatbelt) and Windows (AppContainer) only, and this is {}",
            std::env::consts::OS
        ));
    }
    if policy.network_filter.is_some() && !cfg!(any(target_os = "linux", target_os = "macos")) {
        return Some(format!(
            "a per-host network allow-list is implemented on Linux (the view's empty network namespace) and macOS (a Seatbelt rule for one loopback port) only; on {} the choices are no network or the host's whole network",
            std::env::consts::OS
        ));
    }
    let Some(launcher) = spec.launcher.as_deref() else {
        return Some("no launcher was given".to_string());
    };
    if !is_launcher(launcher) {
        return Some(format!("`{}` is not a launcher", launcher.display()));
    }
    let exposed = |path: &Path| {
        policy
            .read_only
            .iter()
            .chain(&policy.read_write)
            .any(|exposure| path.starts_with(exposure))
    };
    if !exposed(directory) {
        return Some(format!(
            "the working directory {} is not inside anything the view exposes",
            directory.display()
        ));
    }
    if exposed(&policy.scratch) {
        return Some(format!(
            "the launcher's scratch directory {} is inside an exposure, which would show the command its own report",
            policy.scratch.display()
        ));
    }
    None
}

/// The command line to run when no view is built, and what is known about its limits. Limits are
/// requested through a launcher; if there is none, or it is not one, the command runs as given and
/// the report says that nothing was applied.
fn effective_command(spec: &ExecSpec) -> (Vec<String>, LimitReport) {
    if !spec.limits.any() {
        return (spec.argv.clone(), LimitReport::unlimited());
    }
    if cfg!(windows) {
        // No launcher is involved: the host places the command in a job object as it starts it, and
        // the report is completed from what the kernel says about that job once the command ran.
        return (
            spec.argv.clone(),
            LimitReport::not_applied(&spec.limits, "the job object was not read back"),
        );
    }
    let Some(launcher) = spec.launcher.as_deref() else {
        return (
            spec.argv.clone(),
            LimitReport::not_applied(&spec.limits, "no launcher was given"),
        );
    };
    if !cfg!(unix) {
        return (
            spec.argv.clone(),
            LimitReport::not_applied(
                &spec.limits,
                "resource limits are not available on this platform",
            ),
        );
    }
    if !is_launcher(launcher) {
        return (
            spec.argv.clone(),
            LimitReport::not_applied(
                &spec.limits,
                format!("`{}` is not a launcher", launcher.display()),
            ),
        );
    }
    (
        launcher_argv(launcher, &spec.limits, None, &spec.argv),
        LimitReport::applied(&spec.limits),
    )
}

fn spawn(
    directory: &Path,
    spec: &ExecSpec,
    argv: &[String],
    isolated: Option<&Isolated>,
) -> Result<(Child, Tree), String> {
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .current_dir(directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // The child starts from an empty environment. Without this the child inherits everything the
    // parent has -- including provider credentials -- and the scrub below only ever overrode
    // names, so the promise of a scrubbed environment was not kept.
    command.env_clear();
    for (name, value) in inherited_environment(std::env::vars(), spec.env_allowlist.as_deref()) {
        command.env(name, value);
    }
    if let Some(isolated) = isolated {
        for (name, value) in &isolated.env {
            command.env(name, value);
        }
    }
    for (name, value) in &spec.env {
        command.env(name, value);
    }
    if isolated.is_some() {
        // Where the view puts them, whatever the host's `HOME` was or the command asked for.
        if let Some(isolated) = isolated {
            command.env("HOME", &isolated.home);
            if cfg!(windows) {
                // Windows builds an AppContainer process's package temp directory under
                // %LOCALAPPDATA% and refuses to start one (error 203) when it is not set. Point
                // all three at the private home, so nothing of the real profile is named.
                for name in ["USERPROFILE", "LOCALAPPDATA", "APPDATA"] {
                    command.env(name, &isolated.home);
                }
            }
            for name in ["TMPDIR", "TEMP", "TMP"] {
                command.env(name, &isolated.tmp);
            }
        }
    }
    command.env("APORIA_SANDBOX", "1");
    // The child leads a process group of its own, so that [`end_tree`] can end it and everything it
    // started. Without this a timeout killed the direct child and left its workers running.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        spawn_in_job(&mut command, spec)
    }
    #[cfg(not(windows))]
    {
        command
            .spawn()
            .map(|child| (child, Tree::default()))
            .map_err(|error| format!("cannot start `{}`: {error}", spec.argv[0]))
    }
}

/// Start the command suspended, put it in a job object, and only then let it run, so that it and
/// everything it starts are in the job from its first instruction. Not being able to do that is a
/// refusal: a tree that cannot be ended is not something to run.
#[cfg(windows)]
fn spawn_in_job(command: &mut Command, spec: &ExecSpec) -> Result<(Child, Tree), String> {
    use aporia_hardening::job::{Job, JobLimits};
    use std::os::windows::process::CommandExt;
    const CREATE_SUSPENDED: u32 = 0x0000_0004;
    let job = Job::create(&JobLimits {
        memory_bytes: spec.limits.memory_bytes,
        active_processes: spec
            .limits
            .tasks
            .map(|tasks| u32::try_from(tasks.min(MAX_TREE_TASKS)).unwrap_or(u32::MAX)),
        cpu_seconds: spec.limits.cpu_seconds,
    })
    .map_err(|error| {
        format!(
            "cannot create the job object for `{}`: {error}",
            spec.argv[0]
        )
    })?;
    command.creation_flags(CREATE_SUSPENDED);
    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot start `{}`: {error}", spec.argv[0]))?;
    if let Err(error) = job.assign_and_resume(&child) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!(
            "cannot place `{}` in its job object, so its process tree could not be ended: {error}",
            spec.argv[0]
        ));
    }
    Ok((child, Tree { job: Some(job) }))
}

/// What ends a command's descendants: a process group on Unix (the child leads one), a job object on
/// Windows (the child and everything it starts are in one).
#[derive(Default)]
struct Tree {
    #[cfg(windows)]
    job: Option<aporia_hardening::job::Job>,
}

impl Tree {
    /// Kill everything the child started that is still running. Best effort: the usual case is that
    /// there is nothing left, which is not an error.
    #[cfg_attr(not(windows), allow(clippy::unused_self))]
    fn end_descendants(&self, child: &Child) {
        #[cfg(unix)]
        {
            use rustix::process::{Pid, Signal, kill_process_group};
            if let Some(group) = i32::try_from(child.id()).ok().and_then(Pid::from_raw) {
                let _ = kill_process_group(group, Signal::KILL);
            }
        }
        #[cfg(windows)]
        {
            let _ = child;
            if let Some(job) = &self.job {
                job.terminate();
            }
        }
        #[cfg(not(any(unix, windows)))]
        let _ = child;
    }

    /// Say what the job did and what it did not, in the limit report. Only a job reads back from the
    /// kernel; elsewhere the launcher's own report stands.
    #[cfg_attr(not(windows), allow(clippy::unused_self))]
    fn describe_into(&self, report: &mut LimitReport, requested: &ResourceLimits) {
        #[cfg(windows)]
        if let Some(job) = &self.job {
            report.note_job(&job.readback(), requested);
        }
        #[cfg(not(windows))]
        let _ = (report, requested);
    }
}

enum WaitEnd {
    Exited(ExitStatus),
    TimedOut,
    Cancelled,
    Failed(String),
}

fn wait_for(
    child: &mut Child,
    tree: &Tree,
    deadline: Instant,
    cancel: Option<&AtomicBool>,
) -> WaitEnd {
    loop {
        if cancel.is_some_and(|flag| flag.load(Ordering::SeqCst)) {
            end_tree(child, tree);
            return WaitEnd::Cancelled;
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                // The child is gone; anything it left running is not part of the result and would
                // go on writing into the workspace after the tool result is recorded.
                tree.end_descendants(child);
                return WaitEnd::Exited(status);
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    end_tree(child, tree);
                    return WaitEnd::TimedOut;
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => {
                end_tree(child, tree);
                return WaitEnd::Failed(format!("cannot wait for the child: {error}"));
            }
        }
    }
}

/// End the child and everything it started, and reap the child.
fn end_tree(child: &mut Child, tree: &Tree) {
    tree.end_descendants(child);
    let _ = child.kill();
    let _ = child.wait();
}

fn finish_capture(
    stdout_state: &Arc<Mutex<CaptureState>>,
    stderr_state: &Arc<Mutex<CaptureState>>,
) -> (Captured, Captured, bool) {
    let deadline = Instant::now() + DRAIN_GRACE;
    loop {
        let out_done = stdout_state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .done;
        let err_done = stderr_state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .done;
        if out_done && err_done || Instant::now() >= deadline {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let (stdout, out_done) = snapshot(stdout_state);
    let (stderr, err_done) = snapshot(stderr_state);
    (stdout, stderr, out_done && err_done)
}

fn failure(reason: String, started: Instant, complete: bool, limits: LimitReport) -> ExecOutcome {
    ExecOutcome {
        status: ExecStatus::LaunchFailed(reason),
        exit_code: None,
        signal: None,
        duration_ms: elapsed(started),
        stdout: Captured::empty(),
        stderr: Captured::empty(),
        output_complete: complete,
        limits,
        isolation: IsolationReport::not_requested(),
    }
}

#[cfg(unix)]
fn terminating_signal(status: ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

#[cfg(not(unix))]
fn terminating_signal(_status: ExitStatus) -> Option<i32> {
    None
}

impl ExecOutcome {
    /// How the process ended, as a phrase that completes "`prog` …": `exited 3`, or
    /// `was terminated by signal 9 (SIGKILL)` when a signal ended it, which has no exit code.
    #[must_use]
    pub fn ended_by(&self) -> String {
        match (self.exit_code, self.signal) {
            (Some(code), _) => format!("exited {code}"),
            (None, Some(signal)) => {
                let mut text = format!(
                    "was terminated by signal {signal} ({})",
                    signal_name(signal)
                );
                if let Some(limit) = self.limit_hit() {
                    let _ = write!(text, ", the {limit} limit set for this command");
                }
                text
            }
            (None, None) => "ended without an exit status".to_string(),
        }
    }

    /// The limit the signal that ended the process names, when limits were applied. `SIGXCPU` and
    /// `SIGXFSZ` are sent by the kernel for exactly these two limits. A memory or task limit shows up
    /// as a failed allocation or `fork` inside the program, which has no signal to point at, so it is
    /// not claimed here.
    #[must_use]
    pub fn limit_hit(&self) -> Option<&'static str> {
        if !self.limits.applied {
            return None;
        }
        match self.signal? {
            24 => Some("CPU-time"),
            25 => Some("file-size"),
            _ => None,
        }
    }
}

/// The conventional name of a signal that ends a process, for a sentence a person can read.
#[must_use]
pub fn signal_name(signal: i32) -> &'static str {
    match signal {
        1 => "SIGHUP",
        2 => "SIGINT",
        3 => "SIGQUIT",
        4 => "SIGILL",
        6 => "SIGABRT",
        7 => "SIGBUS",
        8 => "SIGFPE",
        9 => "SIGKILL",
        11 => "SIGSEGV",
        13 => "SIGPIPE",
        14 => "SIGALRM",
        15 => "SIGTERM",
        24 => "SIGXCPU",
        25 => "SIGXFSZ",
        _ => "an unnamed signal",
    }
}

fn elapsed(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    /// The line is the one a macOS 15 runner printed.
    #[test]
    fn a_program_that_sandbox_exec_could_not_start_did_not_run() {
        let line = "sandbox-exec: execvp() of 'nope' failed: No such file or directory\n";
        assert_eq!(
            seatbelt_could_not_start("nope", Some(71), line).as_deref(),
            Some("cannot start `nope`: No such file or directory")
        );
        // A program may end with 71, or print such a line about another one.
        assert_eq!(seatbelt_could_not_start("nope", Some(71), "x\n"), None);
        assert_eq!(seatbelt_could_not_start("nope", Some(1), line), None);
        assert_eq!(seatbelt_could_not_start("other", Some(71), line), None);
    }

    #[test]
    #[cfg(unix)]
    fn a_host_allow_list_is_never_degraded_to_the_whole_network() {
        let scratch = std::env::temp_dir().join(format!("aporia-degrade-{}", std::process::id()));
        let base = IsolationPolicy::new(scratch).with_mode(IsolationMode::AllowDegraded);
        let run = |policy: IsolationPolicy| {
            let spec = ExecSpec::new(vec!["echo".to_string(), "ran".to_string()])
                .with_isolation(policy, Path::new("/nonexistent/launcher"));
            exec_in(Path::new("/tmp"), &spec)
        };
        // Degraded runs are allowed, and without a filter the command runs, labelled.
        let plain = run(base.clone());
        assert_eq!(plain.isolation.level, crate::IsolationLevel::Degraded);
        assert!(plain.stdout.text.contains("ran"));
        // With a filter the same permission does not hand it the host's network.
        let filtered =
            run(base.with_network_filter(crate::NetworkFilter::parse(["crates.io"]).unwrap()));
        assert_eq!(filtered.isolation.level, crate::IsolationLevel::Refused);
        assert!(
            !filtered.stdout.text.contains("ran"),
            "the command must not have run"
        );
    }

    #[test]
    fn a_host_filter_is_refused_by_name_where_nothing_can_enforce_it() {
        let policy = IsolationPolicy::new(PathBuf::from("/nonexistent/scratch"))
            .with_network_filter(crate::NetworkFilter::parse(["crates.io"]).unwrap());
        let spec = ExecSpec::new(vec!["x".to_string()]);
        let reason = isolation_unavailable(Path::new("/nonexistent"), &spec, &policy)
            .expect("no launcher was given, so something is always unavailable here");
        if cfg!(any(target_os = "linux", target_os = "macos")) {
            assert!(!reason.contains("allow-list"), "{reason}");
        } else {
            assert!(reason.contains("allow-list"), "{reason}");
            assert!(
                reason.contains("Linux") && reason.contains("macOS"),
                "{reason}"
            );
        }
    }

    use super::*;

    #[test]
    fn the_inherited_environment_loses_credential_shaped_names() {
        let vars = vec![
            ("PATH".to_string(), "/bin".to_string()),
            ("CARGO_HOME".to_string(), "/cargo".to_string()),
            ("OPENAI_API_KEY".to_string(), "sk-secret".to_string()),
            ("AWS_REGION".to_string(), "eu-west-1".to_string()),
            ("MY_SECRET".to_string(), "hunter2".to_string()),
            ("GH_TOKEN".to_string(), "ghp_x".to_string()),
        ];
        let kept = retained_environment(vars);
        let names: Vec<&str> = kept.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            vec!["PATH", "CARGO_HOME"],
            "the filter kept or dropped the wrong names"
        );
    }

    #[test]
    fn an_allowlist_keeps_only_listed_names_and_still_refuses_credentials() {
        let vars = vec![
            ("PATH".to_string(), "/bin".to_string()),
            ("HOME".to_string(), "/home/user".to_string()),
            ("OPENAI_API_KEY".to_string(), "sk-secret".to_string()),
            ("LANG".to_string(), "C".to_string()),
        ];
        let allowlist = vec![
            "PATH".to_string(),
            "LANG".to_string(),
            "OPENAI_API_KEY".to_string(),
        ];
        let kept = inherited_environment(vars, Some(&allowlist));
        let names: Vec<&str> = kept.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, vec!["PATH", "LANG"]);
    }

    #[test]
    fn no_allowlist_keeps_the_name_policy_scrub() {
        let vars = vec![
            ("PATH".to_string(), "/bin".to_string()),
            ("MY_SECRET".to_string(), "hunter2".to_string()),
        ];
        let kept = inherited_environment(vars, None);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].0, "PATH");
    }
}
