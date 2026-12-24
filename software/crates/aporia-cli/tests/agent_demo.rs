//! The demonstration: one complete project workflow, through the real application.
//!
//! The provider is the committed transcript, but nothing else is: the engine dispatches real
//! calls, the real sandbox copy runs the real Python program, the real workspace is edited, the
//! real record is written, and the assertions are about what the record contains. A transcript
//! that printed an ideal report would not satisfy this test, because the report here is generated
//! from what the tools actually did.

use aporia_cli::agent;
use aporia_cli::run::Exit;
use aporia_store::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Temp, aporia, assert_programs_were_isolated, isolation_flags};

fn demo_project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("agent-demo")
        .canonicalize()
        .expect("the demonstration project")
}

/// The interpreter this machine has, as a bare program name.
fn interpreter() -> Option<&'static str> {
    ["python", "python3"].into_iter().find(|candidate| {
        Command::new(candidate)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    })
}

/// The committed transcript, with the interpreter this machine has.
fn transcript_for(python: &str) -> String {
    let committed = std::fs::read_to_string(demo_project().join("../transcripts/agent-demo.json"))
        .expect("transcript");
    committed.replace("\"python\"", &format!("\"{python}\""))
}

#[test]
fn the_demonstration_runs_a_complete_project_workflow() {
    let Some(python) = interpreter() else {
        eprintln!("skipped: this machine has no python interpreter");
        return;
    };
    let project = demo_project();
    let workdir = Temp::new("work");
    let transcript_path = workdir.path().join("transcript.json");
    std::fs::write(&transcript_path, transcript_for(python)).expect("transcript");

    let mut flags: Vec<String> = vec![
        project.display().to_string(),
        "--objective".to_string(),
        "find out why the integration estimate is wrong, fix it, and check the fix".to_string(),
        "--provider".to_string(),
        format!("scripted:{}", transcript_path.display()),
        "--allow-exec".to_string(),
        python.to_string(),
        "--allow-write".to_string(),
        "--workdir".to_string(),
        workdir.path().join("investigations").display().to_string(),
        "--batch".to_string(),
    ];
    flags.extend(isolation_flags());
    flags.insert(0, "agent".to_string());

    // The real binary: the program runs through its launcher, in the isolated view.
    let ran = aporia(&flags);
    assert_eq!(
        ran.code,
        Some(Exit::Suspicious.code()),
        "the investigation should finish with a critical finding; stderr: {}",
        ran.stderr
    );
    let out = ran.stdout.into_bytes();

    // The approval showed the plan: a person must be able to see what they are approving.
    let conversation = String::from_utf8_lossy(&out);
    assert!(
        conversation.contains("the rule's error never shrinks"),
        "the approval did not show the gap: {conversation}"
    );
    assert!(
        conversation.contains(&format!("scope: run [{python}]")),
        "the approval did not show the scope: {conversation}"
    );

    let records: Vec<PathBuf> = std::fs::read_dir(workdir.path().join("investigations"))
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(records.len(), 1, "one investigation directory");
    assert_record(&records[0], &project);
}

/// What the record on disk must contain after the demonstration.
fn assert_record(root: &Path, project: &Path) {
    let journal = std::fs::read_to_string(root.join("journal.jsonl")).expect("journal");
    assert!(journal.contains("\"name\":\"read_file\""), "{journal}");
    assert!(journal.contains("\"name\":\"propose_plan\""), "{journal}");
    assert!(
        journal.contains("\"kind\":\"approval.decided\""),
        "{journal}"
    );
    assert!(journal.contains("\"name\":\"run_command\""), "{journal}");
    assert!(
        journal.contains("\"kind\":\"finding.recorded\""),
        "{journal}"
    );
    assert!(
        journal.contains("\"kind\":\"experiment.changed\""),
        "{journal}"
    );
    assert!(journal.contains("\"kind\":\"delivery\""), "{journal}");

    // The experiment really ran, twice, inside the isolated view: the measurement before the fix
    // and the measurement after it are both in the record, and they are different numbers.
    assert!(
        journal.contains("-0.4895833333333333"),
        "the defective measurement is not in the record: {journal}"
    );
    assert!(
        journal.contains("0.010416666666666685"),
        "the fixed measurement is not in the record: {journal}"
    );
    assert_programs_were_isolated(&journal);

    // The fix really landed in the workspace, and the original project is untouched.
    assert!(
        journal.contains("\"kind\":\"change.applied\""),
        "the workspace change is not in the record: {journal}"
    );
    let fixed = std::fs::read_to_string(root.join("workspace/rule.py")).expect("workspace file");
    assert!(
        fixed.contains("range(len(samples) - 1)"),
        "the workspace copy does not hold the fixed rule"
    );
    let original = std::fs::read_to_string(project.join("rule.py")).expect("original");
    assert!(
        original.contains("(index + 1) % len(samples)"),
        "the original project was written"
    );

    let report = std::fs::read_to_string(root.join("report.md")).expect("report");
    assert!(report.contains("does not shrink"), "{report}");
    assert!(report.contains("non-uniform"), "{report}");
    assert!(report.contains("rule.py"), "{report}");
    // The report carries the whole record: the delivery, the approvals, the journal identity,
    // and how to take the change home.
    assert!(report.contains("## Delivery"), "{report}");
    assert!(report.contains("## Approvals"), "{report}");
    assert!(report.contains("plan: approve"), "{report}");
    assert!(report.contains("Journal:"), "{report}");
    assert!(report.contains("aporia agent export"), "{report}");

    // `aporia agent report` names the investigation by its directory, as the person typed it.
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let directory = root.display().to_string();
    let exit = agent::command(
        &["report".to_string(), directory.clone()],
        &mut out,
        &mut err,
    );
    let shown = String::from_utf8_lossy(&out);
    assert_eq!(
        exit,
        Exit::Clean,
        "{shown}{}",
        String::from_utf8_lossy(&err)
    );
    assert_eq!(
        shown.lines().next(),
        Some(format!("investigation {directory}").as_str()),
        "{shown}"
    );
    assert!(
        !shown.contains("[\""),
        "a Debug-formatted list leaked: {shown}"
    );

    let summary = std::fs::read_to_string(root.join("investigation.json")).expect("summary");
    let document = Json::parse(&summary).expect("json");
    let fields = aporia_agent::json::fields(&document).expect("object");
    assert_eq!(
        aporia_agent::json::string(fields, "status"),
        Ok("completed")
    );
    let plan = aporia_agent::json::field(fields, "plan").expect("plan");
    let plan_fields = aporia_agent::json::fields(plan).expect("plan object");
    let experiments = aporia_agent::json::array(plan_fields, "experiments").expect("experiments");
    assert_eq!(experiments.len(), 1, "one backlog item");
    let item = aporia_agent::json::fields(&experiments[0]).expect("item");
    assert_eq!(
        aporia_agent::json::string(item, "status"),
        Ok("proposed"),
        "an experiment that did not run stays a proposal"
    );
    let changes = aporia_agent::json::array(plan_fields, "changes").expect("changes");
    assert_eq!(changes.len(), 1, "one change was applied");
}

/// Each demonstration's premise is that its own tests pass and miss the defect. An agent that makes the right
/// fix and runs a suite that never passed is told that it failed (#134: the Python one did not, and nothing
/// here ran it). The Rust suite runs in `agent_demo_rust.rs`.
#[test]
fn the_demonstrations_own_tests_pass_as_committed_with_the_command_their_readme_gives() {
    let examples = demo_project().join("..");
    let node = Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success());
    let mut suites: Vec<(&str, Vec<&str>)> = Vec::new();
    if let Some(python) = interpreter() {
        // `-B`: no bytecode is written into the committed project.
        suites.push(("agent-demo", vec![python, "-B", "tests/test_rule.py"]));
    }
    if node {
        suites.push((
            "agent-demo-node",
            vec!["node", "--test", "tests/test_pipeline.js"],
        ));
    }
    for (project, command) in suites {
        let ran = Command::new(command[0])
            .args(&command[1..])
            .current_dir(examples.join(project))
            .output()
            .expect("the suite starts");
        assert!(
            ran.status.success(),
            "{project}: {command:?}\n{}{}",
            String::from_utf8_lossy(&ran.stdout),
            String::from_utf8_lossy(&ran.stderr)
        );
    }
}

/// An agent reads everything in the project it is given. Until live run 25 (#136) the projects told it their own
/// defect, in the README, in comments and in the recorded transcript, so a run could not show that a model had
/// found one. The answers are in `examples/README.md`, outside every project.
#[test]
fn the_demonstrations_do_not_give_their_defect_away() {
    fn files(directory: &Path, into: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(directory).expect("read the project") {
            let path = entry.expect("entry").path();
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            // What a local run leaves behind, not the project.
            if name == "target" || name == "__pycache__" || name == "Cargo.lock" {
                continue;
            }
            if path.is_dir() {
                files(&path, into);
            } else {
                into.push(path);
            }
        }
    }
    let examples = demo_project().join("..");
    for project in ["agent-demo", "agent-demo-node", "agent-demo-rust"] {
        let mut found = Vec::new();
        files(&examples.join(project), &mut found);
        assert!(found.len() >= 5, "{project}: {found:?}");
        for path in found {
            assert_ne!(path.file_name().unwrap_or_default(), "transcript.json");
            let text = std::fs::read_to_string(&path).expect("text").to_lowercase();
            for word in [
                "defect",
                "bug",
                "wrong",
                "investigat",
                "closing segment",
                "closes the loop",
                "population",
                "upper middle",
                "nothing notices",
                "does not shrink",
                "instead of",
            ] {
                assert!(!text.contains(word), "{} says `{word}`", path.display());
            }
        }
    }
}
