//! A Windows job object around one command: the tree ends together and is bounded together, and the
//! report says only what the kernel read back.
//!
//! The command is the fixture binary. No launcher is involved on Windows -- the host starts the
//! command suspended, places it in a job, and resumes it -- so these run natively in CI (Windows
//! runners) and nowhere else.
#![cfg(windows)]

use aporia_sandbox::{ExecSpec, ExecStatus, ResourceLimits, Sandbox};
use std::path::Path;
use std::time::{Duration, Instant};

mod common;
use common::Temp;

fn fixture() -> &'static str {
    env!("CARGO_BIN_EXE_sandbox-fixture")
}

fn sandbox() -> (Temp, Sandbox) {
    let temp = Temp::new("job");
    let source = temp.path().join("source");
    std::fs::create_dir_all(&source).expect("source");
    std::fs::write(source.join("model.ap"), b"model x { }\n").expect("source file");
    let (sandbox, _) = Sandbox::create(&source, &temp.path().join("workspace")).expect("copy");
    (temp, sandbox)
}

fn run(limits: ResourceLimits, timeout_ms: u64, args: &[&str]) -> aporia_sandbox::ExecOutcome {
    let (_temp, sandbox) = sandbox();
    let mut argv = vec![fixture().to_string()];
    argv.extend(args.iter().map(|arg| (*arg).to_string()));
    sandbox.exec(
        &ExecSpec::new(argv)
            .with_timeout(timeout_ms)
            .with_limits(limits, Path::new(fixture())),
    )
}

/// Whether the system still lists a process with this id.
fn is_alive(pid: u32) -> bool {
    let listing = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .output()
        .expect("tasklist");
    String::from_utf8_lossy(&listing.stdout)
        .split_whitespace()
        .any(|word| word == pid.to_string())
}

fn gone_within(pid: u32, seconds: u64) -> bool {
    let until = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < until {
        if !is_alive(pid) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    !is_alive(pid)
}

#[test]
fn the_job_is_read_back_and_reported_with_the_limits_that_it_enforced() {
    let limits = ResourceLimits {
        memory_bytes: Some(1 << 30),
        tasks: Some(64),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 20_000, &["echo", "hello"]);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert_eq!(outcome.exit_code, Some(0), "{outcome:?}");
    assert!(outcome.limits.applied, "{:?}", outcome.limits);
    let note = outcome.limits.notes.join(" ");
    assert!(note.contains("kill_on_close=true"), "{note}");
    assert!(note.contains("breakaway=false"), "{note}");
    assert!(
        note.contains(&format!("memory_limit={}", 1_u64 << 30)),
        "{note}"
    );
    assert!(note.contains("active_process_limit=64"), "{note}");
}

#[test]
fn a_limit_a_job_cannot_carry_is_reported_as_not_applied() {
    let limits = ResourceLimits {
        file_bytes: Some(1 << 20),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 20_000, &["echo", "x"]);
    assert_eq!(outcome.exit_code, Some(0), "{outcome:?}");
    assert!(!outcome.limits.applied, "{:?}", outcome.limits);
    assert!(
        outcome
            .limits
            .describe()
            .contains("not enforced on Windows: file_bytes"),
        "{}",
        outcome.limits.describe()
    );
}

#[test]
fn a_detached_worker_does_not_outlive_the_command_that_started_it() {
    // `detach` starts a worker that sleeps for a minute and exits at once. Nothing in the host's
    // process-group handling reaches it; the job does.
    let outcome = run(ResourceLimits::none(), 20_000, &["detach", "60000"]);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    let pid: u32 = outcome
        .stdout
        .text
        .split_whitespace()
        .last()
        .and_then(|word| word.parse().ok())
        .unwrap_or_else(|| panic!("no worker id in {:?}", outcome.stdout.text));
    assert!(
        gone_within(pid, 10),
        "the detached worker {pid} is still running after the command ended"
    );
}

#[test]
fn a_timeout_ends_the_whole_tree() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![
        fixture().to_string(),
        "tree".into(),
        "3".into(),
        "1".into(),
    ])
    .with_timeout(300)
    .with_limits(
        ResourceLimits {
            tasks: Some(64),
            ..ResourceLimits::none()
        },
        Path::new(fixture()),
    );
    let started = Instant::now();
    let outcome = sandbox.exec(&spec);
    assert_eq!(outcome.status, ExecStatus::Timeout, "{outcome:?}");
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "the timeout was not enforced promptly"
    );
}

#[test]
fn the_memory_limit_covers_the_tree_not_one_process() {
    // Each of four children holds 200 MiB, which fits a 512 MiB limit on its own; four of them do not.
    let limits = ResourceLimits {
        memory_bytes: Some(512 << 20),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 30_000, &["tree", "4", "200"]);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    let report = outcome.stdout.text.trim().to_string();
    assert!(
        !report.contains("finished 4"),
        "the tree was not bounded as a whole: {report}"
    );
}

#[test]
fn a_command_that_wants_more_memory_than_the_job_allows_is_refused_it() {
    let limits = ResourceLimits {
        memory_bytes: Some(256 << 20),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 30_000, &["hold", "1024", "0"]);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert_ne!(outcome.exit_code, Some(0), "{outcome:?}");
}

#[test]
fn the_process_count_limit_covers_the_tree() {
    let limits = ResourceLimits {
        tasks: Some(3),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 30_000, &["tree", "8", "1"]);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert!(
        !outcome.stdout.text.contains("finished 8"),
        "all eight children ran under a three-process limit: {}",
        outcome.stdout.text
    );
}

#[test]
fn isolation_is_refused_by_default_and_the_degraded_run_says_why() {
    use aporia_sandbox::{IsolationMode, IsolationPolicy};
    let (temp, sandbox) = sandbox();
    let scratch = temp.path().join("scratch");
    let spec = ExecSpec::new(vec![fixture().to_string(), "echo".into(), "x".into()]);

    let refused = sandbox.exec(
        &spec
            .clone()
            .with_isolation(IsolationPolicy::new(scratch.clone()), Path::new(fixture())),
    );
    assert!(
        matches!(refused.status, ExecStatus::LaunchFailed(_)),
        "{refused:?}"
    );
    assert!(
        refused
            .isolation
            .describe()
            .starts_with("isolation REFUSED"),
        "{}",
        refused.isolation.describe()
    );
    assert_eq!(refused.stdout.text, "");

    let mut policy = IsolationPolicy::new(scratch);
    policy.mode = IsolationMode::AllowDegraded;
    let degraded = sandbox.exec(&spec.with_isolation(policy, Path::new(fixture())));
    assert_eq!(degraded.exit_code, Some(0), "{degraded:?}");
    let said = degraded.isolation.describe();
    assert!(said.starts_with("isolation DEGRADED"), "{said}");
    assert!(said.contains("job object"), "{said}");
    assert!(said.contains("AppContainer"), "{said}");
}
