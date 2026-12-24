//! The third demonstration: a complete project workflow on a Rust crate, where the program the agent
//! runs inside the sandbox is `cargo`. The defect is an even-window median, the check example
//! measures it, the fix lands in the workspace, the project's own tests run, and the before and
//! after numbers are in the record. Nothing is simulated except the provider.
//!
//! Unlike the Node demonstration this one starts the real `aporia` binary rather than calling the
//! command in-process: the sandbox's resource limits are applied by the binary itself (its hidden
//! launcher mode), so only the real binary shows a real build running under them.

use aporia_cli::run::Exit;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Temp, assert_programs_were_isolated, isolation_flags};

fn demo_project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("agent-demo-rust")
        .canonicalize()
        .expect("the demonstration project")
}

fn cargo_available() -> bool {
    Command::new("cargo")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
#[allow(clippy::too_many_lines)] // one workflow, asserted in order
fn the_rust_crate_workflow_runs_end_to_end_under_the_sandbox_limits() {
    if !cargo_available() {
        eprintln!("skipped: this machine has no cargo");
        return;
    }
    let project = demo_project();
    let workdir = Temp::new("work");
    let output = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .args([
            "agent",
            &project.display().to_string(),
            "--objective",
            "find out why the median is wrong, fix the even case, and check the fix",
            "--provider",
            &format!(
                "scripted:{}",
                project
                    .join("../transcripts/agent-demo-rust.json")
                    .display()
            ),
            "--allow-exec",
            "cargo",
            "--allow-write",
            "--workdir",
            &workdir.path().join("investigations").display().to_string(),
            "--batch",
        ])
        .args(isolation_flags())
        .output()
        .expect("run aporia");
    assert_eq!(
        output.status.code(),
        Some(Exit::Suspicious.code()),
        "the investigation should finish with a critical finding; stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let records: Vec<PathBuf> = std::fs::read_dir(workdir.path().join("investigations"))
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(records.len(), 1);
    let root = &records[0];
    let journal = std::fs::read_to_string(root.join("journal.jsonl")).expect("journal");

    for needle in [
        "\"name\":\"read_file\"",
        "\"name\":\"propose_plan\"",
        "\"kind\":\"approval.decided\"",
        "\"name\":\"run_command\"",
        "\"kind\":\"finding.recorded\"",
        "\"kind\":\"experiment.changed\"",
        "\"kind\":\"delivery\"",
        "\"kind\":\"change.applied\"",
    ] {
        assert!(journal.contains(needle), "missing {needle}");
    }

    // What `cargo` said, for the failure message: a build that cannot start is easier to read here
    // than in a journal line.
    let commands: Vec<&str> = journal
        .lines()
        .filter(|line| line.contains("\"kind\":\"tool.completed\"") && line.contains("run_command"))
        .collect();
    let commands = commands.join("\n");
    // What the host derived from this machine's `PATH`, for a failure message: where the toolchain is
    // differs between runners, and this is the part that decides what the command can reach.
    let derived = aporia_sandbox::exposure::toolchain(
        &std::env::var("PATH").unwrap_or_default(),
        std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .as_deref(),
        std::env::var_os("CARGO_HOME")
            .map(std::path::PathBuf::from)
            .as_deref(),
        std::env::var_os("RUSTUP_HOME")
            .map(std::path::PathBuf::from)
            .as_deref(),
    );

    // The tests pass before and after: they never covered the even case. The check is what notices.
    assert!(
        journal.contains("test result: ok. 3 passed"),
        "the project's tests did not run; the commands were:\n{commands}\nPATH={:?}\nthe toolchain exposure derived from it: {derived:?}",
        std::env::var("PATH")
    );
    assert!(
        journal.contains("\\\"median\\\": 5,") && journal.contains("\\\"median_error\\\": 0.5}"),
        "the defective measurement is not in the record; the commands were:\n{commands}"
    );
    assert!(
        journal.contains("\\\"median\\\": 4.5,") && journal.contains("\\\"median_error\\\": 0}"),
        "the fixed measurement is not in the record; the commands were:\n{commands}"
    );

    // The record says what limits `cargo` ran under. Where the platform has them, they were applied:
    // a real build did not need more than the defaults allow.
    assert!(journal.contains("limits: "), "no limits line in the record");
    #[cfg(unix)]
    {
        assert!(
            journal.contains("(applied)"),
            "the limits were not applied to a real cargo run"
        );
        assert!(
            !journal.contains("NOT applied"),
            "a limit was refused for a real cargo run"
        );
    }

    // `cargo` ran in the isolated view: the toolchain read-only, a private home, no network.
    assert_programs_were_isolated(&journal);

    // The fix landed in the workspace; the original project is untouched.
    let fixed = std::fs::read_to_string(root.join("workspace/src/lib.rs")).expect("workspace");
    assert!(fixed.contains("/ 2.0"), "{fixed}");
    let original = std::fs::read_to_string(project.join("src/lib.rs")).expect("original");
    assert!(
        original.contains("sorted[sorted.len() / 2]"),
        "the original was written"
    );
    assert!(
        !project.join("target").exists(),
        "cargo built inside the original project, not the copy"
    );

    // The record verifies, and the report carries the comparison and the way home.
    aporia_agent::verify_record(root).expect("record verifies");
    let report = std::fs::read_to_string(root.join("report.md")).expect("report");
    assert!(report.contains("median_error"), "{report}");
    assert!(report.contains("## Delivery"), "{report}");
    assert!(report.contains("aporia agent export"), "{report}");
}
