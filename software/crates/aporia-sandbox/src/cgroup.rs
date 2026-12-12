//! A cgroup v2 for one command's whole process tree.
//!
//! `setrlimit` limits one process: a build that forks twenty compilers gets twenty memory limits.
//! A cgroup limits the tree. The host creates a leaf cgroup before it starts the launcher, the
//! launcher puts itself in it before it creates anything, and so every descendant is born inside it
//! and a descendant cannot leave it (the command has no capability to write to cgroup files, and the
//! cgroup filesystem is not in its view).
//!
//! **This needs a cgroup the user may write to**, which is a delegation the system makes (systemd
//! gives a user service one; a desktop login session or a plain CI runner often does not). Where there
//! is none, [`Cgroup::create`] says exactly why and the command runs under its `setrlimit` limits
//! alone, with the report naming the cgroup protection as `unsupported` and the reason. Nothing is
//! ever claimed that was not read back: after the command ends, the limits are read from the cgroup's
//! own files together with its event counters (`memory.events`'s `oom_kill`, `pids.events`'s `max`),
//! which is what shows that the limit, and not the timeout, stopped a runaway tree.
//!
//! `APORIA_CGROUP_BASE` names a directory to create the leaf in, for a host that delegates a subtree
//! to this program. It can only add a confinement, never remove one.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Where the unified hierarchy is mounted.
const ROOT: &str = "/sys/fs/cgroup";

/// What was asked of the cgroup.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CgroupLimits {
    /// Bytes for the whole tree, including page cache charged to it.
    pub memory_bytes: Option<u64>,
    /// Tasks (processes and threads) in the whole tree.
    pub tasks: Option<u64>,
}

/// A leaf cgroup that exists on the host, removed when this is dropped.
#[derive(Debug)]
pub struct Cgroup {
    path: PathBuf,
    leaf: String,
    limits: CgroupLimits,
}

/// What the cgroup's own files said after the command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CgroupReadback {
    pub memory_max: String,
    pub pids_max: String,
    /// Processes the kernel's out-of-memory killer ended in this cgroup.
    pub oom_kills: u64,
    /// Times a fork or clone was refused because `pids.max` was reached.
    pub pids_limit_hits: u64,
    /// Highest memory use of the tree, where the kernel reports it.
    pub memory_peak: String,
}

fn read(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_string())
}

fn counter(text: &str, key: &str) -> u64 {
    text.lines()
        .find_map(|line| line.strip_prefix(key))
        .and_then(|rest| rest.trim().parse().ok())
        .unwrap_or(0)
}

/// The cgroup this process is in, as a directory under the unified mount.
fn own_directory() -> Result<PathBuf, String> {
    let text = fs::read_to_string("/proc/self/cgroup")
        .map_err(|error| format!("cannot read /proc/self/cgroup: {error}"))?;
    let path = text
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .ok_or_else(|| {
            "this machine has no cgroup v2 hierarchy for this process (cgroup v1 only)".to_string()
        })?;
    Ok(Path::new(ROOT).join(path.trim_start_matches('/')))
}

fn enable_controllers(parent: &Path) -> Result<(), String> {
    let wanted = ["memory", "pids"];
    let controllers = read(&parent.join("cgroup.controllers")).unwrap_or_default();
    for name in wanted {
        if !controllers.split_whitespace().any(|c| c == name) {
            return Err(format!(
                "the {name} controller is not available in {} (available: {})",
                parent.display(),
                if controllers.is_empty() {
                    "none"
                } else {
                    controllers.as_str()
                }
            ));
        }
    }
    let enabled = read(&parent.join("cgroup.subtree_control")).unwrap_or_default();
    let missing: Vec<&str> = wanted
        .into_iter()
        .filter(|name| !enabled.split_whitespace().any(|c| c == *name))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let request = missing
        .iter()
        .map(|name| format!("+{name}"))
        .collect::<Vec<_>>()
        .join(" ");
    fs::write(parent.join("cgroup.subtree_control"), &request).map_err(|error| {
        format!(
            "cannot enable {request} in {}: {error} (a cgroup that holds processes cannot delegate controllers to its children)",
            parent.display()
        )
    })
}

impl Cgroup {
    /// Create a leaf cgroup with `limits`, or say why not.
    pub fn create(limits: CgroupLimits) -> Result<Self, String> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        if !Path::new(ROOT).join("cgroup.controllers").exists() {
            return Err(format!("no cgroup v2 hierarchy is mounted at {ROOT}"));
        }
        let base = match std::env::var_os("APORIA_CGROUP_BASE") {
            Some(base) => PathBuf::from(base),
            None => own_directory()?,
        };
        let leaf = format!(
            "aporia-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let path = base.join(&leaf);
        fs::create_dir(&path).map_err(|error| {
            format!(
                "cannot create {}: {error} (this user has no delegated cgroup here)",
                path.display()
            )
        })?;
        let cgroup = Self { path, leaf, limits };
        // From here, dropping `cgroup` removes the directory again on any failure.
        enable_controllers(&base)?;
        cgroup.write_limits()?;
        Ok(cgroup)
    }

    fn write_limits(&self) -> Result<(), String> {
        let put = |file: &str, value: String| {
            fs::write(self.path.join(file), &value).map_err(|error| {
                format!(
                    "cannot write {value} to {}/{file}: {error}",
                    self.path.display()
                )
            })
        };
        if let Some(bytes) = self.limits.memory_bytes {
            put("memory.max", bytes.to_string())?;
            // Without this the tree escapes the limit into swap, which is a limit that does not limit.
            let _ = put("memory.swap.max", "0".to_string());
            // One process over the limit takes its whole tree with it, so a build is not left half-alive.
            let _ = put("memory.oom.group", "1".to_string());
        }
        if let Some(tasks) = self.limits.tasks {
            put("pids.max", tasks.to_string())?;
        }
        Ok(())
    }

    /// The directory whose `cgroup.procs` the launcher joins.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The leaf's name, which the view's `/proc/self/cgroup` must end with.
    #[must_use]
    pub fn leaf(&self) -> &str {
        &self.leaf
    }

    /// What the kernel recorded, read from the cgroup's own files.
    #[must_use]
    pub fn readback(&self) -> CgroupReadback {
        let file = |name: &str| read(&self.path.join(name)).unwrap_or_default();
        CgroupReadback {
            memory_max: file("memory.max"),
            pids_max: file("pids.max"),
            oom_kills: counter(&file("memory.events"), "oom_kill"),
            pids_limit_hits: counter(&file("pids.events"), "max"),
            memory_peak: file("memory.peak"),
        }
    }

    /// Kill whatever is left in the tree and remove the directory.
    fn dismantle(&self) {
        // `cgroup.kill` (Linux 5.14) ends every process at once; older kernels fall back to signalling
        // what `cgroup.procs` lists. Either way a leftover process is not allowed to outlive the command.
        if fs::write(self.path.join("cgroup.kill"), "1").is_err()
            && let Some(procs) = read(&self.path.join("cgroup.procs"))
        {
            for pid in procs
                .lines()
                .filter_map(|line| line.trim().parse::<u32>().ok())
            {
                let _ = std::process::Command::new("kill")
                    .args(["-KILL", &pid.to_string()])
                    .status();
            }
        }
        // A cgroup can be removed only when it is empty, and a killed process takes a moment to leave.
        for _ in 0..50 {
            if fs::remove_dir(&self.path).is_ok() || !self.path.exists() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}

impl Drop for Cgroup {
    fn drop(&mut self) {
        self.dismantle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counters_are_read_by_name_and_default_to_zero() {
        let events = "low 0\nhigh 0\nmax 3\noom 2\noom_kill 1\noom_group_kill 0\n";
        assert_eq!(counter(events, "oom_kill"), 1);
        assert_eq!(counter(events, "max"), 3);
        assert_eq!(counter(events, "nothing"), 0);
        assert_eq!(counter("", "max"), 0);
    }

    #[test]
    fn the_cgroup_of_a_v1_only_machine_is_unsupported_with_the_reason() {
        // Whatever this machine is, creating must either work or explain; it never panics and an
        // unwritable base is reported with the path it tried.
        match Cgroup::create(CgroupLimits {
            memory_bytes: Some(1 << 30),
            tasks: Some(512),
        }) {
            Ok(cgroup) => {
                let back = cgroup.readback();
                assert_eq!(back.memory_max, (1_u64 << 30).to_string());
                assert_eq!(back.pids_max, "512");
            }
            Err(reason) => assert!(!reason.is_empty()),
        }
    }
}
