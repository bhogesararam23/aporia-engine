//! A report must not present the model's closing words as something the host recorded.
//!
//! The committed `investigate` transcript is written for another project. Run against this one it
//! plans nothing, approves nothing and runs nothing, and the model still calls `finish` with a
//! summary that says the instrument ran and wrote an archive. The report has to say what the host
//! recorded, label the summary as the model's, and flag the artefact path the host never saw.

use aporia_cli::agent;
use aporia_cli::run::Exit;
use std::path::{Path, PathBuf};

mod common;
use common::Temp;

fn mismatched_run() -> (Temp, String) {
    let project = Temp::new("project");
    std::fs::write(project.path().join("README.md"), "a project\n").expect("project");
    let transcript = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/investigate/projectile.json")
        .canonicalize()
        .expect("the committed transcript");
    let workdir = Temp::new("work");
    let flags: Vec<String> = vec![
        project.path().display().to_string(),
        "--objective".into(),
        "probe".into(),
        "--provider".into(),
        format!("scripted:{}", transcript.display()),
        "--workdir".into(),
        workdir.path().display().to_string(),
        "--batch".into(),
    ];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = agent::command(&flags, &mut out, &mut err);
    assert_eq!(exit, Exit::Clean, "{}", String::from_utf8_lossy(&err));
    let record: PathBuf = std::fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.join("report.md").is_file())
        .expect("one investigation directory");
    let report = std::fs::read_to_string(record.join("report.md")).expect("report");
    (workdir, report)
}

#[test]
fn the_host_counts_come_before_the_models_summary() {
    let (_keep, report) = mismatched_run();
    let counts = report.find("## What the host recorded").expect(&report);
    let delivery = report.find("## Delivery").expect(&report);
    assert!(counts < delivery, "{report}");
    assert!(report.contains("- findings accepted: 0"), "{report}");
    assert!(report.contains("- artefacts registered: 0"), "{report}");
}

#[test]
fn the_summary_is_labelled_as_the_models_and_set_apart() {
    let (_keep, report) = mismatched_run();
    assert!(
        report.contains("## Delivery (the model's own closing summary)"),
        "{report}"
    );
    assert!(report.contains("The host did not verify it"), "{report}");
    assert!(
        report.contains("> The instrument ran in the sandbox copy"),
        "the claim must be quoted, not stated: {report}"
    );
}

#[test]
fn an_artefact_path_the_host_never_recorded_is_flagged() {
    let (_keep, report) = mismatched_run();
    assert!(
        report.contains("did not record as an artefact or a change: `workspace/archives/T1`"),
        "{report}"
    );
    // The footer's claim has to stay true: the model's words are named as the exception.
    assert!(
        report.contains("appear only in the section headed Delivery"),
        "{report}"
    );
}
