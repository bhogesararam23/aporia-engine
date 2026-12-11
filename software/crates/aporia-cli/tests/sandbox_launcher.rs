//! The product's launcher: the hidden `__sandbox-launch` mode of the real `aporia` binary, which is
//! what the agent starts for every project command. The sandbox crate's tests use its own fixture as
//! the launcher; this proves the shipped binary answers the same protocol.
#![cfg(unix)]

use std::process::Command;

fn aporia() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aporia"))
}

#[test]
fn the_binary_identifies_itself_as_a_launcher() {
    let output = aporia()
        .args(["__sandbox-launch", "--probe"])
        .output()
        .expect("run");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "aporia-launcher 1"
    );
    assert!(
        aporia_sandbox::is_launcher(std::path::Path::new(env!("CARGO_BIN_EXE_aporia"))),
        "the library must recognise the binary it will start"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn the_limits_are_in_force_in_the_command_the_binary_starts() {
    let output = aporia()
        .args([
            "__sandbox-launch",
            "--open-files",
            "77",
            "--cpu",
            "9",
            "--",
            "cat",
            "/proc/self/limits",
        ])
        .output()
        .expect("run");
    let table = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "{table} {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let row = |name: &str| {
        table
            .lines()
            .find(|line| line.starts_with(name))
            .unwrap_or("")
            .to_string()
    };
    assert!(row("Max open files").contains("77"), "{table}");
    assert!(row("Max cpu time").contains('9'), "{table}");
}

#[test]
fn a_command_that_cannot_start_is_refused_in_the_launchers_words_with_a_distinct_status() {
    let output = aporia()
        .args(["__sandbox-launch", "--cpu", "5", "--", "/no/such/program"])
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(127));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.starts_with("aporia-launcher:") && stderr.contains("/no/such/program"),
        "{stderr}"
    );
}

#[test]
fn a_malformed_launch_is_refused_not_run_unlimited() {
    for args in [
        vec!["__sandbox-launch", "--cpu", "5", "true"],
        vec!["__sandbox-launch", "--cpu", "many", "--", "true"],
        vec!["__sandbox-launch", "--bogus", "1", "--", "true"],
        vec!["__sandbox-launch", "--cpu", "5", "--"],
    ] {
        let output = aporia().args(&args).output().expect("run");
        assert_eq!(output.status.code(), Some(125), "{args:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).starts_with("aporia-launcher:"),
            "{args:?}"
        );
    }
}
