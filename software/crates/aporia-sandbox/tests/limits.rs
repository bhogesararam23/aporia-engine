//! Resource limits, observed on a real misbehaving child.
//!
//! The launcher under test is the fixture binary (the product's is the `aporia` binary's hidden
//! `__sandbox-launch` mode, which calls the same function). Each test starts a child that does the
//! thing a limit exists for -- spins, allocates, writes, starts threads -- and asserts that the
//! kernel limit, not the wall-clock timeout, ended or refused it.
#![cfg(unix)]

use aporia_sandbox::{ExecSpec, ExecStatus, ResourceLimits, Sandbox};
use std::path::Path;

mod common;
use common::Temp;

fn fixture() -> &'static str {
    env!("CARGO_BIN_EXE_sandbox-fixture")
}

fn sandbox() -> (Temp, Sandbox) {
    let temp = Temp::new("limits");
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

#[test]
fn no_limits_requested_is_reported_as_none() {
    let (_temp, sandbox) = sandbox();
    let outcome = sandbox.exec(&ExecSpec::new(vec![
        fixture().to_string(),
        "echo".into(),
        "x".into(),
    ]));
    assert_eq!(outcome.stdout.text.trim(), "x");
    assert!(!outcome.limits.applied);
    assert_eq!(outcome.limits.describe(), "no resource limits");
}

#[cfg(target_os = "linux")]
#[test]
fn the_limits_are_in_force_in_the_child_not_just_asked_for() {
    let limits = ResourceLimits {
        cpu_seconds: Some(7),
        file_bytes: Some(3 << 20),
        open_files: Some(100),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 20_000, &["limits"]);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert!(outcome.limits.applied, "{:?}", outcome.limits);
    let table = &outcome.stdout.text;
    let row = |name: &str| {
        table
            .lines()
            .find(|line| line.starts_with(name))
            .unwrap_or_else(|| panic!("no `{name}` row in\n{table}"))
            .to_string()
    };
    // `Max cpu time` is soft 7, hard 8: SIGXCPU at 7 s, SIGKILL a second later.
    assert!(
        row("Max cpu time").contains('7') && row("Max cpu time").contains('8'),
        "{table}"
    );
    assert!(
        row("Max file size").contains(&(3 << 20).to_string()),
        "{table}"
    );
    assert!(row("Max open files").contains("100"), "{table}");
}

#[test]
fn a_busy_loop_is_stopped_by_the_cpu_limit_long_before_the_timeout() {
    let limits = ResourceLimits {
        cpu_seconds: Some(1),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 30_000, &["spin"]);
    assert_eq!(
        outcome.status,
        ExecStatus::Completed,
        "the timeout fired instead of the limit: {outcome:?}"
    );
    assert!(
        matches!(outcome.signal, Some(24 | 9)),
        "expected SIGXCPU or SIGKILL, got {:?}",
        outcome.signal
    );
    assert!(outcome.duration_ms < 8_000, "{} ms", outcome.duration_ms);
}

#[cfg(target_os = "linux")]
#[test]
fn unbounded_allocation_stops_at_the_memory_limit() {
    let wanted = "4096";
    let free = run(ResourceLimits::none(), 20_000, &["alloc", wanted]);
    assert!(
        free.stdout
            .text
            .contains(&format!("reserved {wanted} of {wanted}")),
        "the control run must be able to reserve it all: {free:?}"
    );
    let limits = ResourceLimits {
        memory_bytes: Some(512 << 20),
        ..ResourceLimits::none()
    };
    let capped = run(limits, 20_000, &["alloc", wanted]);
    assert_eq!(capped.status, ExecStatus::Completed, "{capped:?}");
    let reached: u64 = capped
        .stdout
        .text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("unexpected output: {:?}", capped.stdout.text));
    assert!(
        reached < 512,
        "the limit did not stop the allocation: {}",
        capped.stdout.text
    );
}

#[test]
fn a_runaway_write_is_stopped_by_the_file_size_limit() {
    let limits = ResourceLimits {
        file_bytes: Some(1 << 20),
        ..ResourceLimits::none()
    };
    let outcome = run(
        limits,
        20_000,
        &["write", "big.bin", &(64usize << 20).to_string()],
    );
    let stopped = outcome.signal == Some(25) || outcome.stdout.text.contains("write failed");
    assert!(stopped, "the 64 MiB write was not stopped: {outcome:?}");
}

/// The task limit counts the whole user, and the kernel exempts a superuser from it. So the test
/// that proves the limit stops thread creation needs an unprivileged user; when the suite runs as
/// root, the child is started as `nobody` for this one test (the CI runners are not root).
#[cfg(target_os = "linux")]
#[test]
fn a_task_limit_stops_thread_creation() {
    use std::os::unix::process::CommandExt;
    let mut command = std::process::Command::new(fixture());
    command.args([
        "__sandbox-launch",
        "--tasks",
        &(aporia_sandbox_task_baseline() + 40).to_string(),
        "--",
        fixture(),
        "tasks",
        "400",
    ]);
    if rustix::process::geteuid().is_root() {
        command.uid(65_534).gid(65_534);
    }
    let output = command.output().expect("launcher");
    let text = String::from_utf8_lossy(&output.stdout);
    let started: usize = text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| {
            panic!(
                "no count in {text:?}; stderr: {}",
                String::from_utf8_lossy(&output.stderr)
            )
        });
    assert!(started < 400, "the task limit never bit: {text}");
}

/// Roughly what `RLIMIT_NPROC` is compared with for this test's user: its tasks right now.
#[cfg(target_os = "linux")]
fn aporia_sandbox_task_baseline() -> u64 {
    use std::os::unix::fs::MetadataExt;
    let uid = if rustix::process::geteuid().is_root() {
        65_534
    } else {
        std::fs::metadata("/proc/self").expect("self").uid()
    };
    std::fs::read_dir("/proc")
        .expect("proc")
        .flatten()
        .filter(|entry| entry.metadata().is_ok_and(|meta| meta.uid() == uid))
        .map(|entry| {
            std::fs::read_dir(entry.path().join("task")).map_or(1, |dir| dir.count() as u64)
        })
        .sum()
}

#[test]
fn a_launcher_that_is_not_one_means_no_limits_and_the_report_says_so() {
    let (_temp, sandbox) = sandbox();
    let limits = ResourceLimits {
        cpu_seconds: Some(5),
        ..ResourceLimits::none()
    };
    // `/bin/echo` ignores `__sandbox-launch --probe` as a launcher would not.
    let spec = ExecSpec::new(vec![fixture().to_string(), "echo".into(), "ran".into()])
        .with_limits(limits, Path::new("/bin/echo"));
    let outcome = sandbox.exec(&spec);
    assert_eq!(
        outcome.stdout.text.trim(),
        "ran",
        "the command must still run"
    );
    assert!(!outcome.limits.applied);
    let text = outcome.limits.describe();
    assert!(
        text.contains("NOT applied") && text.contains("not a launcher"),
        "{text}"
    );
}

#[test]
fn a_command_the_launcher_cannot_start_is_a_launch_failure_in_the_launchers_words() {
    let limits = ResourceLimits {
        cpu_seconds: Some(5),
        ..ResourceLimits::none()
    };
    let (_temp, sandbox) = sandbox();
    let outcome = sandbox.exec(
        &ExecSpec::new(vec!["/no/such/program".to_string()])
            .with_limits(limits, Path::new(fixture())),
    );
    match &outcome.status {
        ExecStatus::LaunchFailed(reason) => {
            assert!(reason.contains("/no/such/program"), "{reason}");
        }
        other => panic!("expected a launch failure, got {other:?}"),
    }
}

#[test]
fn a_command_that_exits_125_on_its_own_is_not_mistaken_for_the_launcher() {
    let limits = ResourceLimits {
        cpu_seconds: Some(5),
        ..ResourceLimits::none()
    };
    let outcome = run(limits, 10_000, &["fail", "125"]);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert_eq!(outcome.exit_code, Some(125));
    assert!(outcome.limits.applied);
}

/// A platform that rejects one limit must not make every command unusable. The launcher refuses
/// before it has run anything, so the command is run again without limits and the record says so.
#[test]
fn a_launcher_that_cannot_apply_a_limit_means_the_command_runs_unlimited_and_says_so() {
    use std::os::unix::fs::PermissionsExt;
    let (temp, sandbox) = sandbox();
    let script = temp.path().join("refusing-launcher");
    std::fs::write(
        &script,
        "#!/bin/sh\nif [ \"$2\" = \"--probe\" ]; then echo 'aporia-launcher 1'; exit 0; fi\n\
         echo 'aporia-launcher: cannot apply `--memory 1`: Invalid argument' >&2\nexit 125\n",
    )
    .expect("script");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let limits = ResourceLimits {
        memory_bytes: Some(1),
        cpu_seconds: Some(5),
        ..ResourceLimits::none()
    };
    let outcome = sandbox.exec(
        &ExecSpec::new(vec![
            fixture().to_string(),
            "echo".into(),
            "still ran".into(),
        ])
        .with_limits(limits, &script),
    );
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert_eq!(outcome.stdout.text.trim(), "still ran");
    assert!(!outcome.limits.applied);
    let text = outcome.limits.describe();
    assert!(
        text.contains("NOT applied")
            && text.contains("ran without limits")
            && text.contains("Invalid argument"),
        "{text}"
    );
}
