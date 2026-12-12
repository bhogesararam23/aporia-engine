//! The isolation flags, through the real binary: what is refused at the command line, and what
//! a grant leaves in the record.

use aporia_cli::run::Exit;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Temp, aporia, isolation_flags};

fn demo_project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("agent-demo-node")
        .canonicalize()
        .expect("the demonstration project")
}

fn base_flags(workdir: &Path) -> Vec<String> {
    let project = demo_project();
    vec![
        "agent".to_string(),
        project.display().to_string(),
        "--objective".to_string(),
        "find out why the variance is wrong, fix the estimator, and check the fix".to_string(),
        "--provider".to_string(),
        format!("scripted:{}", project.join("transcript.json").display()),
        "--allow-exec".to_string(),
        "node".to_string(),
        "--allow-write".to_string(),
        "--workdir".to_string(),
        workdir.join("investigations").display().to_string(),
        "--batch".to_string(),
    ]
}

#[test]
fn an_exposure_that_would_defeat_the_view_is_refused_before_anything_starts() {
    let workdir = Temp::new("work");
    let fake_home = Temp::new("home");
    std::fs::create_dir_all(fake_home.path().join(".ssh")).expect("ssh");
    let mut cases = vec![(
        fake_home.path().join(".ssh").display().to_string(),
        "credentials",
    )];
    // `/` is the filesystem root only on Unix, which is also the only place a view is built.
    if cfg!(unix) {
        cases.push(("/".to_string(), "root"));
    }
    cases.push(("/nonexistent-aporia-cache".to_string(), "a missing path"));
    for (exposure, why) in cases {
        let mut flags = base_flags(workdir.path());
        flags.extend(["--expose-ro".to_string(), exposure]);
        let ran = aporia(&flags);
        assert_eq!(
            ran.code,
            Some(Exit::Usage.code()),
            "{why} should be a usage error; stderr: {}",
            ran.stderr
        );
    }
    assert!(
        !workdir.path().join("investigations").exists(),
        "a refused exposure must not have started an investigation"
    );
}

#[test]
fn a_network_grant_is_recorded_and_shown_on_every_result() {
    if !Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        eprintln!("skipped: this machine has no node interpreter");
        return;
    }
    let workdir = Temp::new("work");
    let mut flags = base_flags(workdir.path());
    flags.push("--allow-network".to_string());
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    assert_eq!(ran.code, Some(Exit::Suspicious.code()), "{}", ran.stderr);

    let record = std::fs::read_dir(workdir.path().join("investigations"))
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    let journal = std::fs::read_to_string(record.join("journal.jsonl")).expect("journal");
    assert!(
        journal.contains("\"network\":\"allowed\""),
        "the grant is part of session.started"
    );
    if cfg!(target_os = "linux") && std::env::var_os("APORIA_TEST_DEGRADED").is_none() {
        // The view was still built; only the network differs from the default.
        assert!(
            journal.contains("isolation enforced"),
            "a network grant is not a reason to drop the rest of the view"
        );
        assert!(
            !journal.contains("network denied"),
            "a result must not claim a denied network under a grant"
        );
    }
}
