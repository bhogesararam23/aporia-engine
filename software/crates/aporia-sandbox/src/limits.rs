//! Resource limits for a command the sandbox runs, and the launcher that applies them.
//!
//! The workspace forbids `unsafe`, and the only way to give a child a limit *before* it runs is
//! `pre_exec`, which is unsafe. The way around it is a launcher: the host starts a small program
//! that sets the limits on itself with `setrlimit` (the safe wrapper in `rustix`) and then replaces
//! itself with the command (`exec`, which keeps the process id, so the sandbox's process-group kill
//! still reaches it). The launcher is the `aporia` binary's own hidden `__sandbox-launch` mode.
//!
//! What this is, stated once so nobody has to infer it: a set of kernel limits on each process of
//! the command, on Unix. It is not a jail. It does not restrict what the command can read or which
//! network it can reach; `documentation/limitations.md` says so. And every outcome carries a
//! [`LimitReport`] saying which limits were requested, whether they were applied, and what is known
//! not to be enforced here -- so the record never claims more than the machine did.
//!
//! | limit | kernel resource | what stops the command |
//! |---|---|---|
//! | CPU time | `RLIMIT_CPU` | `SIGXCPU`, then `SIGKILL` one second later |
//! | memory | `RLIMIT_DATA` (Linux only) | allocation fails |
//! | tasks | `RLIMIT_NPROC` | `fork`/thread creation fails |
//! | one file's size | `RLIMIT_FSIZE` | `SIGXFSZ`, or the write fails |
//! | open files | `RLIMIT_NOFILE` | `open` fails |

use std::path::{Path, PathBuf};

/// The limits to request for one command. `None` means "not limited here".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResourceLimits {
    /// CPU seconds a single process may use (not wall-clock; each process of a tree has its own).
    pub cpu_seconds: Option<u64>,
    /// Bytes of private writable memory per process. Linux only: macOS rejects `RLIMIT_AS` outright
    /// (`EINVAL`) and `RLIMIT_DATA` is not enforced there, so [`ResourceLimits::standard`] does not
    /// ask for a memory limit anywhere else, and the report lists only what was asked.
    pub memory_bytes: Option<u64>,
    /// Tasks (processes and threads) the *user* may have, counted across the whole user.
    pub tasks: Option<u64>,
    /// The largest file one process may write.
    pub file_bytes: Option<u64>,
    /// Open file descriptors per process.
    pub open_files: Option<u64>,
}

/// The processors this process may use; one where that cannot be asked.
fn cores() -> u64 {
    std::thread::available_parallelism().map_or(1, |count| count.get() as u64)
}

const GIB: u64 = 1024 * 1024 * 1024;

impl ResourceLimits {
    /// No limits: today's behaviour, and what a caller that wants none asks for.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The limits the agent applies to a project command by default.
    ///
    /// They are ceilings for a runaway, not budgets for a build: CPU is the wall-clock timeout on
    /// every core of the machine, because one process may keep them all busy, memory (Linux only) is half of physical memory and at most
    /// 16 GiB, one file may be 4 GiB, and the user may gain at most 1024 tasks over what already runs
    /// (`RLIMIT_NPROC` is a per-user count, so a fixed number would either be below what the user
    /// already runs and stop every `fork`, or so high it stopped nothing; where the count cannot be
    /// read the limit is left off and the report says so).
    #[must_use]
    pub fn standard(timeout_ms: u64) -> Self {
        Self {
            // A job's CPU limit is summed over the whole tree, so a parallel build would reach a
            // limit of timeout+1 seconds long before its wall-clock deadline; on Windows the
            // deadline is the CPU bound.
            cpu_seconds: if cfg!(windows) {
                None
            } else {
                Some(
                    timeout_ms
                        .div_ceil(1000)
                        .saturating_add(1)
                        .saturating_mul(cores()),
                )
            },
            memory_bytes: if cfg!(any(target_os = "linux", windows)) {
                Some(physical_memory().map_or(8 * GIB, |bytes| (bytes / 2).clamp(GIB, 16 * GIB)))
            } else {
                None
            },
            // A job counts the processes of its own tree, not of the user, so no baseline is needed.
            tasks: if cfg!(windows) {
                Some(1024)
            } else {
                current_tasks().map(|now| now.saturating_add(1024))
            },
            // No file-size or descriptor limit exists for a Windows process, so none is requested
            // there and the report does not list one as if it were.
            file_bytes: if cfg!(windows) { None } else { Some(4 * GIB) },
            open_files: None,
        }
    }

    fn entries(&self) -> Vec<(&'static str, u64)> {
        [
            ("cpu_seconds", self.cpu_seconds),
            ("memory_bytes", self.memory_bytes),
            ("tasks", self.tasks),
            ("file_bytes", self.file_bytes),
            ("open_files", self.open_files),
        ]
        .into_iter()
        .filter_map(|(name, value)| value.map(|value| (name, value)))
        .collect()
    }

    /// Whether any limit was requested.
    #[must_use]
    pub fn any(&self) -> bool {
        !self.entries().is_empty()
    }

    /// How many limits were requested.
    #[must_use]
    pub fn entries_count(&self) -> usize {
        self.entries().len()
    }
}

/// What the sandbox can say about the limits of one command afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitReport {
    /// Each requested limit as `(name, value)`.
    pub requested: Vec<(String, u64)>,
    /// The launcher applied every requested limit before the command started.
    pub applied: bool,
    /// What is known not to be enforced, or why nothing was applied. Never empty when
    /// `requested` is not fully enforced.
    pub notes: Vec<String>,
}

impl LimitReport {
    /// A command run with no limits requested.
    #[must_use]
    pub fn unlimited() -> Self {
        Self {
            requested: Vec::new(),
            applied: false,
            notes: vec!["no resource limits were requested".to_string()],
        }
    }

    pub(crate) fn applied(limits: &ResourceLimits) -> Self {
        let notes = enforcement_caveats(limits);
        Self {
            requested: owned(limits),
            applied: true,
            notes,
        }
    }

    /// What the job object that bounded this command's tree enforced, as the kernel reported it.
    /// Only the three limits a job can carry are enforced; any other that was requested says so.
    #[cfg(windows)]
    pub(crate) fn note_job(
        &mut self,
        back: &aporia_hardening::job::JobReadback,
        requested: &ResourceLimits,
    ) {
        let enforced = |asked: Option<u64>, got: u64| asked.is_none_or(|_| got != 0);
        let memory = enforced(requested.memory_bytes, back.memory_limit);
        let tasks = enforced(requested.tasks, u64::from(back.active_process_limit));
        let cpu = enforced(requested.cpu_seconds, back.cpu_limit_seconds);
        let mut unsupported = Vec::new();
        if requested.file_bytes.is_some() {
            unsupported.push("file_bytes");
        }
        if requested.open_files.is_some() {
            unsupported.push("open_files");
        }
        self.applied = back.kill_on_close
            && !back.breakaway_allowed
            && memory
            && tasks
            && cpu
            && unsupported.is_empty()
            && !self.requested.is_empty();
        self.notes.clear();
        self.notes.push(format!(
            "windows job object, read back from the kernel: kill_on_close={} breakaway={} memory_limit={} active_process_limit={} cpu_limit_seconds={} peak_memory={} processes_started={} processes_still_active={}; limits apply to the whole tree",
            back.kill_on_close,
            back.breakaway_allowed,
            back.memory_limit,
            back.active_process_limit,
            back.cpu_limit_seconds,
            back.peak_memory,
            back.total_processes,
            back.active_processes,
        ));
        if !unsupported.is_empty() {
            self.notes.push(format!(
                "not enforced on Windows: {}",
                unsupported.join(", ")
            ));
        }
    }

    pub(crate) fn not_applied(limits: &ResourceLimits, why: impl Into<String>) -> Self {
        Self {
            requested: owned(limits),
            applied: false,
            notes: vec![why.into()],
        }
    }

    /// One line for a person: `cpu_seconds=121 memory_bytes=… (applied)` or why it was not.
    #[must_use]
    pub fn describe(&self) -> String {
        if self.requested.is_empty() {
            return "no resource limits".to_string();
        }
        let list: Vec<String> = self
            .requested
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect();
        let state = if self.applied {
            "applied"
        } else {
            "NOT applied"
        };
        let mut text = format!("{} ({state})", list.join(" "));
        for note in &self.notes {
            text.push_str("; ");
            text.push_str(note);
        }
        text
    }
}

fn owned(limits: &ResourceLimits) -> Vec<(String, u64)> {
    limits
        .entries()
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect()
}

/// What this platform is known not to enforce, for the limits that were requested.
fn enforcement_caveats(limits: &ResourceLimits) -> Vec<String> {
    let mut notes = Vec::new();
    if limits.tasks.is_some() && is_superuser() {
        notes.push(
            "the task limit does not bind a superuser (the kernel exempts root from RLIMIT_NPROC)"
                .to_string(),
        );
    }
    notes
}

#[cfg(unix)]
fn is_superuser() -> bool {
    rustix::process::geteuid().is_root()
}

#[cfg(not(unix))]
fn is_superuser() -> bool {
    false
}

/// Total physical memory, where the platform says so.
fn physical_memory() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = text.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    kib.checked_mul(1024)
}

/// How many tasks (processes and threads) the current user has now, where `/proc` says so.
fn current_tasks() -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let me = std::fs::metadata("/proc/self").ok()?.uid();
        let mut tasks = 0_u64;
        for entry in std::fs::read_dir("/proc").ok()?.flatten() {
            let name = entry.file_name();
            if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            if entry.metadata().ok().map(|meta| meta.uid()) != Some(me) {
                continue;
            }
            tasks += std::fs::read_dir(entry.path().join("task"))
                .map_or(1, |dir| dir.count() as u64)
                .max(1);
        }
        Some(tasks)
    }
    #[cfg(not(unix))]
    {
        None
    }
}

/// The argument that selects the launcher mode of the `aporia` binary.
pub const LAUNCHER_ARG: &str = "__sandbox-launch";

/// What `__sandbox-launch --probe` prints, so a host can tell a launcher from any other program.
pub const LAUNCHER_PROBE_REPLY: &str = "aporia-launcher 1";

/// The exit status the launcher uses when it could not apply a limit or start the command. A
/// command can also exit with it; the launcher's message on stderr starts with [`LAUNCHER_PREFIX`],
/// which is what the host looks for.
pub const LAUNCHER_FAILURE: i32 = 125;

/// Starts every line the launcher writes about itself.
pub const LAUNCHER_PREFIX: &str = "aporia-launcher:";

/// Whether `program` is a launcher: it answers the probe. Asked once per path per process.
#[must_use]
pub fn is_launcher(program: &Path) -> bool {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock, PoisonError};
    static KNOWN: OnceLock<Mutex<HashMap<std::path::PathBuf, bool>>> = OnceLock::new();
    let known = KNOWN.get_or_init(Mutex::default);
    if let Some(answer) = known
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(program)
    {
        return *answer;
    }
    let answer = std::process::Command::new(program)
        .args([LAUNCHER_ARG, "--probe"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .is_ok_and(|output| {
            output.status.success()
                && String::from_utf8_lossy(&output.stdout).trim() == LAUNCHER_PROBE_REPLY
        });
    known
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(program.to_path_buf(), answer);
    answer
}

/// The isolation half of a launcher command line: the policy and the per-command paths the host
/// chose for it.
pub(crate) struct IsolationRequest<'a> {
    pub policy: &'a crate::isolation::IsolationPolicy,
    /// The directory the command starts in; it must be inside an exposure.
    pub cwd: &'a Path,
    /// A directory of this one command's own, where the launcher builds the root.
    pub scratch: &'a Path,
    /// The file the launcher writes what it measured to.
    pub report: &'a Path,
    /// The cgroup the launcher joins before it creates anything, if one could be made.
    pub cgroup: Option<&'a crate::cgroup::Cgroup>,
    /// The socket of the host's filtering proxy, when the policy grants named hosts only. The launcher
    /// relays a loopback port inside the view to it.
    pub net_proxy: Option<&'a Path>,
}

/// The argv that makes `launcher` run `argv` under `limits`, and under `isolation` when given.
#[must_use]
pub(crate) fn launcher_argv(
    launcher: &Path,
    limits: &ResourceLimits,
    isolation: Option<&IsolationRequest<'_>>,
    argv: &[String],
) -> Vec<String> {
    let mut line = vec![
        launcher.to_string_lossy().to_string(),
        LAUNCHER_ARG.to_string(),
    ];
    for (flag, value) in [
        ("--cpu", limits.cpu_seconds),
        ("--memory", limits.memory_bytes),
        ("--tasks", limits.tasks),
        ("--file-size", limits.file_bytes),
        ("--open-files", limits.open_files),
    ] {
        if let Some(value) = value {
            line.push(flag.to_string());
            line.push(value.to_string());
        }
    }
    if let Some(request) = isolation {
        let path = |path: &Path| path.to_string_lossy().to_string();
        line.push("--isolate".to_string());
        line.push("--net".to_string());
        line.push(
            match request.policy.network {
                crate::isolation::NetworkAccess::Denied => "deny",
                crate::isolation::NetworkAccess::Allowed => "allow",
            }
            .to_string(),
        );
        if request.policy.require_hardening {
            line.push("--require-hardening".to_string());
        }
        if request.policy.seccomp != crate::isolation::SeccompProfile::Denylist {
            line.extend([
                "--seccomp".to_string(),
                request.policy.seccomp.as_str().to_string(),
            ]);
        }
        if let Some(cap) = request.policy.landlock_abi_cap {
            line.extend(["--landlock-abi-cap".to_string(), cap.to_string()]);
        }
        if let Some(cgroup) = request.cgroup {
            line.extend(["--cgroup".to_string(), path(cgroup.path())]);
        }
        if let Some(proxy) = request.net_proxy {
            line.extend(["--net-proxy".to_string(), path(proxy)]);
        }
        line.extend(["--scratch".to_string(), path(request.scratch)]);
        line.extend(["--report".to_string(), path(request.report)]);
        line.extend(["--cwd".to_string(), path(request.cwd)]);
        line.extend([
            "--tmp-bytes".to_string(),
            request.policy.tmp_bytes.to_string(),
        ]);
        if let Some(home) = &request.policy.home {
            line.extend(["--home".to_string(), path(home)]);
        }
        for exposed in &request.policy.read_only {
            line.extend(["--ro".to_string(), path(exposed)]);
        }
        for exposed in &request.policy.read_write {
            line.extend(["--rw".to_string(), path(exposed)]);
        }
    }
    line.push("--".to_string());
    line.extend(argv.iter().cloned());
    line
}

/// The launcher. `args` are what follows `__sandbox-launch`. On success this does not return: the
/// process becomes the command. It returns only an exit status, for a probe or a failure.
#[must_use]
pub fn run_launcher(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some("--probe") {
        println!("{LAUNCHER_PROBE_REPLY}");
        return 0;
    }
    // The macOS view's self-test, run by `sandbox-exec` under the profile it tests.
    if args.first().map(String::as_str) == Some("--seatbelt-probe") {
        if let [_, canary, home, workspace, network, port, proxy @ ..] = args {
            print!(
                "{}",
                crate::seatbelt::run_probe(&crate::seatbelt::ProbeTargets {
                    canary: PathBuf::from(canary),
                    real_home: PathBuf::from(home),
                    workspace: PathBuf::from(workspace),
                    network: network == "net",
                    loopback_port: port.parse().unwrap_or(0),
                    proxy_port: proxy.first().and_then(|port| port.parse().ok()),
                })
            );
            return 0;
        }
        eprintln!(
            "{LAUNCHER_PREFIX} --seatbelt-probe takes a canary, a home, a workspace, net|nonet, a port and optionally the proxy's port"
        );
        return LAUNCHER_FAILURE;
    }
    // The Windows view: the probe, run inside the container it tests, and the command itself.
    if args.first().map(String::as_str) == Some("--appcontainer-probe") {
        if let [_, canary, home, workspace, network, port] = args {
            print!(
                "{}",
                crate::appcontainer::run_probe(&crate::appcontainer::ProbeTargets {
                    canary: PathBuf::from(canary),
                    real_home: PathBuf::from(home),
                    workspace: PathBuf::from(workspace),
                    network: network == "net",
                    loopback_port: port.parse().unwrap_or(0),
                })
            );
            return 0;
        }
        eprintln!(
            "{LAUNCHER_PREFIX} --appcontainer-probe takes a canary, a home, a workspace, net|nonet and a port"
        );
        return LAUNCHER_FAILURE;
    }
    if args.first().map(String::as_str) == Some("--appcontainer-handle-probe") {
        if let [_, handle, marker] = args {
            print!(
                "{}",
                crate::appcontainer::run_handle_probe(handle.parse().unwrap_or(0), marker)
            );
            return 0;
        }
        eprintln!("{LAUNCHER_PREFIX} --appcontainer-handle-probe takes a handle and a marker");
        return LAUNCHER_FAILURE;
    }
    if args.first().map(String::as_str) == Some("--appcontainer") {
        return crate::appcontainer::launch(args);
    }
    launch(args)
}

/// A command line the launcher understood.
#[cfg(unix)]
pub(crate) struct LaunchArgs {
    /// `(flag, resource, value)` for every limit asked for.
    pub limits: Vec<(String, rustix::process::Resource, u64)>,
    #[cfg(target_os = "linux")]
    pub isolation: Option<crate::jail::IsolationArgs>,
    /// Stage two of an isolated launch: the process that builds the view and becomes the command.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub stage2: bool,
    pub command: Vec<String>,
}

// One flag per arm; splitting it would only move the arms apart.
#[allow(clippy::too_many_lines)]
#[cfg(unix)]
fn parse_launch_args(args: &[String]) -> Result<LaunchArgs, String> {
    use rustix::process::Resource;
    let Some(split) = args.iter().position(|arg| arg == "--") else {
        return Err("no `--` before the command".to_string());
    };
    let (options, command) = (&args[..split], &args[split + 1..]);
    if command.is_empty() {
        return Err("no command after `--`".to_string());
    }
    let memory = if cfg!(target_os = "linux") {
        Resource::Data
    } else {
        Resource::As
    };
    let mut limits = Vec::new();
    let mut stage2 = false;
    let mut isolate = false;
    #[cfg(target_os = "linux")]
    let mut iso = crate::jail::IsolationArgs {
        network_denied: true,
        scratch: PathBuf::new(),
        read_only: Vec::new(),
        read_write: Vec::new(),
        home: None,
        tmp_bytes: crate::isolation::DEFAULT_TMP_BYTES,
        cwd: PathBuf::from("/"),
        report: PathBuf::new(),
        require_hardening: false,
        landlock_abi_cap: None,
        cgroup: None,
        net_proxy: None,
        seccomp: crate::isolation::SeccompProfile::Denylist,
    };
    let mut index = 0;
    while index < options.len() {
        let flag = options[index].as_str();
        match flag {
            "--stage2" => {
                stage2 = true;
                index += 1;
                continue;
            }
            "--isolate" => {
                isolate = true;
                index += 1;
                continue;
            }
            #[cfg(target_os = "linux")]
            "--require-hardening" => {
                iso.require_hardening = true;
                index += 1;
                continue;
            }
            _ => {}
        }
        let Some(value) = options.get(index + 1) else {
            return Err(format!("`{flag}` needs a value"));
        };
        let number = || {
            value
                .parse::<u64>()
                .map_err(|_| format!("`{flag}` needs a number"))
        };
        match flag {
            "--cpu" => limits.push((flag.to_string(), Resource::Cpu, number()?)),
            "--memory" => limits.push((flag.to_string(), memory, number()?)),
            "--tasks" => limits.push((flag.to_string(), Resource::Nproc, number()?)),
            "--file-size" => limits.push((flag.to_string(), Resource::Fsize, number()?)),
            "--open-files" => limits.push((flag.to_string(), Resource::Nofile, number()?)),
            #[cfg(target_os = "linux")]
            "--net" => match value.as_str() {
                "deny" => iso.network_denied = true,
                "allow" => iso.network_denied = false,
                other => return Err(format!("`--net` takes deny or allow, not `{other}`")),
            },
            #[cfg(target_os = "linux")]
            "--cgroup" => iso.cgroup = Some(PathBuf::from(value)),
            #[cfg(target_os = "linux")]
            "--net-proxy" => iso.net_proxy = Some(PathBuf::from(value)),
            #[cfg(target_os = "linux")]
            "--seccomp" => iso.seccomp = crate::isolation::SeccompProfile::parse(value)?,
            #[cfg(target_os = "linux")]
            "--landlock-abi-cap" => {
                iso.landlock_abi_cap = Some(
                    value
                        .parse::<u32>()
                        .map_err(|_| format!("`{flag}` needs a number"))?,
                );
            }
            #[cfg(target_os = "linux")]
            "--scratch" => iso.scratch = PathBuf::from(value),
            #[cfg(target_os = "linux")]
            "--report" => iso.report = PathBuf::from(value),
            #[cfg(target_os = "linux")]
            "--cwd" => iso.cwd = PathBuf::from(value),
            #[cfg(target_os = "linux")]
            "--home" => iso.home = Some(PathBuf::from(value)),
            #[cfg(target_os = "linux")]
            "--tmp-bytes" => iso.tmp_bytes = number()?,
            #[cfg(target_os = "linux")]
            "--ro" => iso.read_only.push(PathBuf::from(value)),
            #[cfg(target_os = "linux")]
            "--rw" => iso.read_write.push(PathBuf::from(value)),
            other => return Err(format!("unknown option `{other}`")),
        }
        index += 2;
    }
    #[cfg(target_os = "linux")]
    {
        if isolate && (iso.scratch.as_os_str().is_empty() || iso.report.as_os_str().is_empty()) {
            return Err("`--isolate` needs `--scratch` and `--report`".to_string());
        }
        Ok(LaunchArgs {
            limits,
            isolation: isolate.then_some(iso),
            stage2,
            command: command.to_vec(),
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        if isolate {
            return Err("isolation is only available on Linux".to_string());
        }
        Ok(LaunchArgs {
            limits,
            stage2,
            command: command.to_vec(),
        })
    }
}

/// Lower each limit on this process. Only ever lowers: asking for more than the hard limit allows
/// would fail, and a stricter limit already in force is the better one to keep.
#[cfg(unix)]
pub(crate) fn apply_limits(
    limits: &[(String, rustix::process::Resource, u64)],
) -> Result<(), String> {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    for (flag, resource, value) in limits {
        let (resource, value) = (*resource, *value);
        let current = getrlimit(resource);
        let hard = current.maximum.map_or(value, |hard| hard.min(value));
        let soft = current.current.map_or(hard, |soft| soft.min(hard));
        // CPU: `SIGXCPU` at the soft limit, `SIGKILL` at the hard one a second later.
        let hard = if resource == Resource::Cpu {
            current.maximum.map_or(hard + 1, |max| max.min(hard + 1))
        } else {
            hard
        };
        setrlimit(
            resource,
            Rlimit {
                current: Some(soft.min(hard)),
                maximum: Some(hard),
            },
        )
        .map_err(|error| format!("cannot apply `{flag} {value}`: {error}"))?;
    }
    Ok(())
}

#[cfg(unix)]
fn launch(args: &[String]) -> i32 {
    use std::os::unix::process::CommandExt;

    fn refuse(message: &str) -> i32 {
        eprintln!("{LAUNCHER_PREFIX} {message}");
        LAUNCHER_FAILURE
    }

    // First, before anything is opened or parsed: a descriptor the host left open is a way to a file
    // that no path check sees (see `aporia_hardening::descriptors`).
    aporia_hardening::descriptors::close_inherited();
    let parsed = match parse_launch_args(args) {
        Ok(parsed) => parsed,
        Err(message) => return refuse(&message),
    };
    #[cfg(target_os = "linux")]
    if let Some(isolation) = &parsed.isolation {
        return crate::jail::run(&parsed, isolation, args);
    }
    if let Err(message) = apply_limits(&parsed.limits) {
        return refuse(&message);
    }
    let program = &parsed.command[0];
    // `exec` only returns when it failed.
    let error = std::process::Command::new(program)
        .args(&parsed.command[1..])
        .exec();
    eprintln!("{LAUNCHER_PREFIX} cannot start `{program}`: {error}");
    127
}

#[cfg(not(unix))]
fn launch(_args: &[String]) -> i32 {
    eprintln!("{LAUNCHER_PREFIX} resource limits are not available on this platform");
    LAUNCHER_FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_launcher_command_line_names_only_the_limits_requested() {
        let limits = ResourceLimits {
            cpu_seconds: Some(5),
            memory_bytes: None,
            tasks: Some(900),
            file_bytes: None,
            open_files: Some(64),
        };
        let line = launcher_argv(
            Path::new("/bin/aporia"),
            &limits,
            None,
            &["prog".to_string(), "--x".to_string()],
        );
        assert_eq!(
            line,
            [
                "/bin/aporia",
                "__sandbox-launch",
                "--cpu",
                "5",
                "--tasks",
                "900",
                "--open-files",
                "64",
                "--",
                "prog",
                "--x"
            ]
        );
    }

    #[test]
    fn the_standard_limits_scale_with_the_timeout_and_say_what_they_are() {
        let limits = ResourceLimits::standard(30_000);
        // A job's CPU limit is summed over the tree and a Windows process has no file-size limit,
        // so the standard limits there leave both out and say so by not listing them.
        assert_eq!(limits.cpu_seconds, (!cfg!(windows)).then_some(31 * cores()));
        assert_eq!(limits.file_bytes, (!cfg!(windows)).then_some(4 * GIB));
        assert_eq!(
            limits.memory_bytes.is_some_and(|bytes| bytes >= GIB),
            cfg!(any(target_os = "linux", windows)),
            "memory is limited on Linux and Windows and nowhere else"
        );
        assert!(limits.any());
        assert!(!ResourceLimits::none().any());
    }

    #[test]
    fn the_report_never_hides_that_nothing_was_applied() {
        let limits = ResourceLimits {
            cpu_seconds: Some(3),
            ..ResourceLimits::none()
        };
        let report = LimitReport::not_applied(&limits, "no launcher");
        let text = report.describe();
        assert!(
            text.contains("cpu_seconds=3") && text.contains("NOT applied"),
            "{text}"
        );
        assert_eq!(LimitReport::unlimited().describe(), "no resource limits");
    }
}
