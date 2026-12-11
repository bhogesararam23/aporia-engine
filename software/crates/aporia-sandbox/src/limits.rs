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

use std::path::Path;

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

const GIB: u64 = 1024 * 1024 * 1024;

impl ResourceLimits {
    /// No limits: today's behaviour, and what a caller that wants none asks for.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The limits the agent applies to a project command by default.
    ///
    /// They are ceilings for a runaway, not budgets for a build: CPU is the wall-clock timeout (a
    /// busy loop on several threads reaches it sooner), memory (Linux only) is half of physical memory and at most
    /// 16 GiB, one file may be 4 GiB, and the user may gain at most 1024 tasks over what already runs
    /// (`RLIMIT_NPROC` is a per-user count, so a fixed number would either be below what the user
    /// already runs and stop every `fork`, or so high it stopped nothing; where the count cannot be
    /// read the limit is left off and the report says so).
    #[must_use]
    pub fn standard(timeout_ms: u64) -> Self {
        Self {
            cpu_seconds: Some(timeout_ms.div_ceil(1000).max(1).saturating_add(1)),
            memory_bytes: if cfg!(target_os = "linux") {
                Some(physical_memory().map_or(8 * GIB, |bytes| (bytes / 2).clamp(GIB, 16 * GIB)))
            } else {
                None
            },
            tasks: current_tasks().map(|now| now.saturating_add(1024)),
            file_bytes: Some(4 * GIB),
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

/// The argv that makes `launcher` run `argv` under `limits`.
#[must_use]
pub(crate) fn launcher_argv(
    launcher: &Path,
    limits: &ResourceLimits,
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
    launch(args)
}

#[cfg(unix)]
fn launch(args: &[String]) -> i32 {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    use std::os::unix::process::CommandExt;

    fn refuse(message: &str) -> i32 {
        eprintln!("{LAUNCHER_PREFIX} {message}");
        LAUNCHER_FAILURE
    }

    let Some(split) = args.iter().position(|arg| arg == "--") else {
        return refuse("no `--` before the command");
    };
    let (options, command) = (&args[..split], &args[split + 1..]);
    let Some(program) = command.first() else {
        return refuse("no command after `--`");
    };
    let memory = if cfg!(target_os = "linux") {
        Resource::Data
    } else {
        Resource::As
    };
    let mut index = 0;
    while index < options.len() {
        let flag = options[index].as_str();
        let Some(value) = options
            .get(index + 1)
            .and_then(|text| text.parse::<u64>().ok())
        else {
            return refuse(&format!("`{flag}` needs a number"));
        };
        let resource = match flag {
            "--cpu" => Resource::Cpu,
            "--memory" => memory,
            "--tasks" => Resource::Nproc,
            "--file-size" => Resource::Fsize,
            "--open-files" => Resource::Nofile,
            other => return refuse(&format!("unknown option `{other}`")),
        };
        // Only ever lower a limit: asking for more than the hard limit allows would fail, and a
        // stricter limit already in force is the better one to keep.
        let current = getrlimit(resource);
        let hard = current.maximum.map_or(value, |hard| hard.min(value));
        let soft = current.current.map_or(hard, |soft| soft.min(hard));
        // CPU: `SIGXCPU` at the soft limit, `SIGKILL` at the hard one a second later.
        let hard = if resource == Resource::Cpu {
            current.maximum.map_or(hard + 1, |max| max.min(hard + 1))
        } else {
            hard
        };
        if let Err(error) = setrlimit(
            resource,
            Rlimit {
                current: Some(soft.min(hard)),
                maximum: Some(hard),
            },
        ) {
            return refuse(&format!("cannot apply `{flag} {value}`: {error}"));
        }
        index += 2;
    }
    // `exec` only returns when it failed.
    let error = std::process::Command::new(program)
        .args(&command[1..])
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
        assert_eq!(limits.cpu_seconds, Some(31));
        assert_eq!(limits.file_bytes, Some(4 * GIB));
        assert_eq!(
            limits.memory_bytes.is_some_and(|bytes| bytes >= GIB),
            cfg!(target_os = "linux"),
            "memory is limited on Linux and nowhere else"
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
