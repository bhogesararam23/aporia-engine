//! A process tree bounded as a tree, by a cgroup v2, and the report read back from the kernel.
//!
//! These need a cgroup the test may create and write: a delegated subtree (`APORIA_CGROUP_BASE`) or a
//! user session with controllers delegated. A machine without one skips them, and says why, unless
//! `APORIA_REQUIRE_CGROUP=1` is set, which CI sets on a runner where it arranged the delegation: then
//! "unsupported" is a failure, so a green run means the limits were exercised.
#![cfg(target_os = "linux")]

use aporia_sandbox::exposure::system_directories;
use aporia_sandbox::{
    ExecOutcome, ExecSpec, ExecStatus, IsolationPolicy, ProtectionState, ResourceLimits,
};
use std::path::{Path, PathBuf};

mod common;
use common::Temp;

fn fixture() -> &'static str {
    env!("CARGO_BIN_EXE_sandbox-fixture")
}

struct Rig {
    temp: Temp,
    workspace: PathBuf,
}

fn rig(tag: &str) -> Rig {
    let temp = Temp::new(tag);
    let workspace = temp.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(temp.path().join("home")).expect("home");
    Rig { temp, workspace }
}

impl Rig {
    fn run(&self, limits: ResourceLimits, args: &[&str]) -> ExecOutcome {
        let mut policy = IsolationPolicy::new(self.temp.path().join("scratch"))
            .expose_read_only(Path::new(fixture()))
            .expose_read_write(&self.workspace)
            .with_home(&self.temp.path().join("home"));
        for directory in system_directories() {
            policy = policy.expose_read_only(&directory);
        }
        let mut argv = vec![fixture().to_string()];
        argv.extend(args.iter().map(|arg| (*arg).to_string()));
        aporia_sandbox::exec_in(
            &self.workspace,
            &ExecSpec::new(argv)
                .with_timeout(30_000)
                .with_limits(limits, Path::new(fixture()))
                .with_isolation(policy, Path::new(fixture())),
        )
    }
}

fn limits(memory_mib: u64, tasks: u64) -> ResourceLimits {
    ResourceLimits {
        cpu_seconds: Some(60),
        memory_bytes: Some(memory_mib << 20),
        tasks: Some(tasks),
        file_bytes: None,
        open_files: None,
    }
}

/// Whether a cgroup could be made here; when it could not, whether that is a failure.
fn cgroup_available() -> bool {
    let outcome = rig("probe").run(limits(512, 4096), &["echo", "x"]);
    if outcome.isolation.fact("cgroup_status") == Some("enforced") {
        return true;
    }
    assert!(
        std::env::var_os("APORIA_REQUIRE_CGROUP").is_none(),
        "APORIA_REQUIRE_CGROUP is set but: {:?} / {:?}",
        outcome.isolation.fact("cgroup_status"),
        outcome.status
    );
    eprintln!(
        "SKIPPED: no cgroup v2 this user may write ({})",
        outcome
            .isolation
            .fact("cgroup_status")
            .unwrap_or("not reported")
    );
    false
}

macro_rules! require_cgroup {
    () => {
        if !cgroup_available() {
            return;
        }
    };
}

#[test]
fn the_tree_runs_inside_a_cgroup_and_the_limits_are_read_back_from_it() {
    require_cgroup!();
    let outcome = rig("readback").run(limits(512, 300), &["echo", "inside"]);
    assert_eq!(outcome.stdout.text.trim(), "inside");
    let report = &outcome.isolation;
    assert_eq!(report.fact("cgroup_status"), Some("enforced"));
    assert_eq!(
        report.fact("cgroup_memory_max"),
        Some((512_u64 << 20).to_string().as_str())
    );
    assert_eq!(report.fact("cgroup_pids_max"), Some("300"));
    let cgroup = report
        .protections
        .iter()
        .find(|p| p.name == "cgroup")
        .expect("cgroup");
    assert_eq!(cgroup.state, ProtectionState::Enforced, "{cgroup:?}");
    // The cgroup is gone with the command: nothing is left on the host.
    let path = report.fact("cgroup_path").expect("path");
    assert!(!Path::new(path).exists(), "{path} outlived the command");
}

/// Four processes of 100 MiB each: every one fits the per-process limit, so `setrlimit` alone lets
/// them all through. Under a 256 MiB cgroup they cannot all live, and the kernel's own counter says it
/// was the cgroup that ended them, not the timeout.
#[test]
fn a_tree_whose_members_each_fit_is_stopped_when_together_they_do_not() {
    require_cgroup!();
    let rig = rig("tree");
    let roomy = rig.run(limits(2048, 4096), &["tree", "4", "100"]);
    assert_eq!(
        roomy.stdout.text.trim(),
        "tree: started 4, finished 4 of 4",
        "{:?} {}",
        roomy.status,
        roomy.stderr.text
    );
    assert_eq!(roomy.isolation.fact("cgroup_oom_kills"), Some("0"));

    let tight = rig.run(limits(256, 4096), &["tree", "4", "100"]);
    let kills: u64 = tight
        .isolation
        .fact("cgroup_oom_kills")
        .and_then(|n| n.parse().ok())
        .expect("a count");
    assert!(
        kills >= 1,
        "the kernel did not report an OOM kill: {:?} {:?} {}",
        tight.status,
        tight.isolation.measured,
        tight.stdout.text
    );
    assert!(
        !tight.stdout.text.contains("finished 4 of 4"),
        "all four survived a 256 MiB tree: {}",
        tight.stdout.text
    );
    assert!(
        !matches!(tight.status, ExecStatus::Timeout),
        "{:?}",
        tight.status
    );
}

#[test]
fn a_fork_storm_meets_pids_max_not_the_host() {
    require_cgroup!();
    let outcome = rig("storm").run(limits(2048, 100_000), &["tasks", "6000"]);
    let started: u64 = outcome
        .stdout
        .text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("{:?} {}", outcome.status, outcome.stdout.text));
    assert!(started < 5000, "{}", outcome.stdout.text);
    let hits: u64 = outcome
        .isolation
        .fact("cgroup_pids_limit_hits")
        .and_then(|n| n.parse().ok())
        .expect("a count");
    assert!(hits > 0, "{:?}", outcome.isolation.measured);
}

/// Without a cgroup the command still runs under its rlimits and the record says what is missing.
#[test]
fn without_a_cgroup_the_protection_is_unsupported_with_the_reason_never_enforced() {
    // No limit asked, so nothing for a cgroup to bound: independent of the machine.
    let outcome = rig("none").run(ResourceLimits::none(), &["echo", "x"]);
    let status = outcome.isolation.fact("cgroup_status").unwrap_or("");
    assert!(status.starts_with("unsupported:"), "{status}");
    let cgroup = outcome
        .isolation
        .protections
        .iter()
        .find(|p| p.name == "cgroup")
        .expect("cgroup");
    assert_eq!(cgroup.state, ProtectionState::Unsupported);
    assert!(
        outcome
            .isolation
            .not_enforced
            .iter()
            .any(|gap| gap.contains("not per process tree")),
        "{:?}",
        outcome.isolation.not_enforced
    );
}
