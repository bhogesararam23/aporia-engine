//! The session as a person meets it: in a terminal.
//!
//! Everything else in this crate talks to the command through a pipe, where it answers line by line. At a
//! terminal it goes on by itself, takes a message at any time, and asks again when an answer is not one.
//! These tests give it a pseudo-terminal, through Python's `pty` (Unix only).
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Temp, isolation_flags};

fn python() -> Option<&'static str> {
    ["python3", "python"].into_iter().find(|name| {
        Command::new(name)
            .args(["-c", "import pty, os; os.waitstatus_to_exitcode"])
            .output()
            .is_ok_and(|output| output.status.success())
    })
}

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .canonicalize()
        .expect("examples")
}

/// Run the Python demonstration in a terminal, answering as `script` says. The transcript is the committed
/// one, changed by `edit`.
fn in_a_terminal(
    python: &str,
    root: &Path,
    script: &[&str],
    edit: impl Fn(String) -> String,
) -> (i32, String) {
    let transcript = std::fs::read_to_string(examples().join("transcripts/agent-demo.json"))
        .expect("transcript")
        .replace("\"python\"", &format!("\"{python}\""));
    let path = root.join("transcript.json");
    std::fs::write(&path, edit(transcript)).expect("write");
    let out = Command::new(python)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/terminal.py"))
        .args(script)
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_aporia"))
        .arg("agent")
        .arg(examples().join("agent-demo"))
        .args(["--objective", "find out why the estimate is wrong"])
        .args(["--allow-exec", python, "--allow-write"])
        .arg("--provider")
        .arg(format!("scripted:{}", path.display()))
        .arg("--workdir")
        .arg(root.join("work"))
        .args(isolation_flags())
        .output()
        .expect("terminal");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn journal(root: &Path) -> String {
    let record = std::fs::read_dir(root.join("work"))
        .expect("work")
        .next()
        .expect("a record")
        .expect("entry");
    std::fs::read_to_string(record.path().join("journal.jsonl")).expect("journal")
}

#[test]
fn one_approval_is_all_a_whole_investigation_needs() {
    let Some(python) = python() else {
        eprintln!("skipped: no python with pty");
        return;
    };
    let root = Temp::new("terminal");
    // A look at the gaps, a stray Enter and an `ok` are not answers, and none ends the investigation.
    let (code, shown) = in_a_terminal(
        python,
        root.path(),
        &[
            "approve?=>/gaps",
            "approve?=> ",
            "approve?=>ok",
            "approve?=>y",
        ],
        |text| text,
    );
    assert_eq!(code, 1, "a critical finding is exit 1: {shown}");
    assert!(shown.contains("investigation completed"), "{shown}");
    assert!(shown.contains("aporia agent diff "), "{shown}");
}

#[test]
fn a_plan_can_be_sent_back_with_what_should_change() {
    let Some(python) = python() else {
        eprintln!("skipped: no python with pty");
        return;
    };
    let root = Temp::new("sent-back");
    // The scripted model proposes its plan a second time after the first is sent back.
    let twice = |text: String| {
        let document = aporia_store::Json::parse(&text).expect("json");
        let fields = aporia_agent::json::fields(&document).expect("object");
        let mut responses = aporia_agent::json::array(fields, "responses")
            .expect("responses")
            .to_vec();
        let again = responses[1]
            .to_compact()
            .replace("\"call-2\"", "\"call-2b\"");
        responses.insert(2, aporia_store::Json::parse(&again).expect("json"));
        aporia_store::Json::object(vec![
            ("note", aporia_store::Json::text("two proposals")),
            ("responses", aporia_store::Json::Arr(responses)),
        ])
        .to_compact()
    };
    let (code, shown) = in_a_terminal(
        python,
        root.path(),
        &["approve?=>measure it on five grids", "approve?=>y"],
        twice,
    );
    assert_eq!(code, 1, "{shown}");
    assert!(shown.contains("approve plan version 2"), "{shown}");
    let journal = journal(root.path());
    assert!(
        journal.contains("What should change: measure it on five grids"),
        "the model was not told: {journal}"
    );
    assert!(journal.contains("\"kind\":\"approval.returned\""));
}

#[test]
fn hanging_up_at_the_question_leaves_the_question_open() {
    let Some(python) = python() else {
        eprintln!("skipped: no python with pty");
        return;
    };
    let root = Temp::new("hang-up");
    let (code, shown) = in_a_terminal(python, root.path(), &["approve?=>"], |text| text);
    assert_eq!(code, 0, "{shown}");
    assert!(
        shown.contains("left open; continue with: aporia agent resume"),
        "{shown}"
    );
    assert!(!journal(root.path()).contains("\"kind\":\"approval.decided\""));
}
