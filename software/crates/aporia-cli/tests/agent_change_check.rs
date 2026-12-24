//! What a model may say about its own change, through the real binary and the real Python programs.
//!
//! The first live model to change a project (#87, run 15) broke an import, was shown the `ImportError`,
//! and closed with "the experiment output confirms proper convergence". The first test here is that
//! model's own calls, with its own bytes; the others are the two honest endings.

use aporia_cli::run::Exit;
use aporia_store::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;
use common::{Temp, aporia, isolation_flags};

/// What run 15 wrote over `rule.py`, byte for byte.
const RUN_15: &str = "def integrate(samples):\n    total = 0.0\n    for i in range(len(samples) - 1):\n        total += (samples[i+1] - samples[i]) * (samples[i+1] + samples[i]) / 2.0\n    return total";
/// The claim it closed with, shortened.
const CLAIM: &str =
    "the implementation now correctly converges to 1/3; the experiment output confirms it";

fn python() -> Option<&'static str> {
    ["python3", "python"].into_iter().find(|candidate| {
        Command::new(candidate)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    })
}

fn demo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/agent-demo")
        .canonicalize()
        .expect("the demonstration project")
}

fn call(id: usize, name: &str, arguments: Vec<(&str, Json)>) -> Json {
    Json::object(vec![
        ("content", Json::Null),
        (
            "tool_calls",
            Json::Arr(vec![Json::object(vec![
                ("id", Json::text(format!("call-{id}"))),
                ("name", Json::text(name)),
                ("arguments", Json::object(arguments)),
            ])]),
        ),
    ])
}

fn finish(unresolved: &[&str]) -> (&'static str, Vec<(&'static str, Json)>) {
    (
        "finish",
        vec![
            ("summary", Json::text(CLAIM)),
            ("next_steps", Json::Arr(Vec::new())),
            (
                "unresolved",
                Json::Arr(unresolved.iter().copied().map(Json::text).collect()),
            ),
        ],
    )
}

fn experiment(python: &str) -> (&'static str, Vec<(&'static str, Json)>) {
    (
        "run_command",
        vec![
            (
                "argv",
                Json::Arr(vec![Json::text(python), Json::text("experiment.py")]),
            ),
            ("artifacts", Json::Arr(Vec::new())),
        ],
    )
}

fn write(content: &str) -> (&'static str, Vec<(&'static str, Json)>) {
    (
        "write_file",
        vec![
            ("path", Json::text("rule.py")),
            ("content", Json::text(content)),
        ],
    )
}

struct Ended {
    code: Option<i32>,
    stdout: String,
    journal: String,
    report: String,
    summary: Json,
    /// The verdict derived from the finished journal alone.
    derived: Json,
    _workdir: Temp,
}

/// The committed demonstration up to its approved plan, then `calls`.
fn after_the_plan(python: &str, calls: Vec<(&str, Vec<(&str, Json)>)>) -> Ended {
    let committed = std::fs::read_to_string(demo().join("../transcripts/agent-demo.json"))
        .expect("transcript")
        .replace("\"python\"", &format!("\"{python}\""));
    let committed = Json::parse(&committed).expect("json");
    let mut responses: Vec<Json> = committed
        .get("responses")
        .and_then(Json::as_array)
        .expect("responses")[..2]
        .to_vec();
    for (index, (name, arguments)) in calls.into_iter().enumerate() {
        responses.push(call(100 + index, name, arguments));
    }
    let workdir = Temp::new("change-check");
    let transcript = workdir.path().join("transcript.json");
    let text = Json::object(vec![("responses", Json::Arr(responses))]).to_pretty();
    std::fs::write(&transcript, text).expect("transcript");
    let mut flags = vec![
        "agent".to_string(),
        demo().display().to_string(),
        "--objective".to_string(),
        "find out why the estimate is wrong, fix it, and check the fix".to_string(),
        "--provider".to_string(),
        format!("scripted:{}", transcript.display()),
        "--allow-exec".to_string(),
        python.to_string(),
        "--allow-write".to_string(),
        "--batch".to_string(),
        "--workdir".to_string(),
        workdir.path().join("inv").display().to_string(),
    ];
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    let record = std::fs::read_dir(workdir.path().join("inv"))
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    let read = |name: &str| std::fs::read_to_string(record.join(name)).expect(name);
    Ended {
        code: ran.code,
        stdout: ran.stdout,
        journal: read("journal.jsonl"),
        report: read("report.md"),
        summary: Json::parse(&read("investigation.json")).expect("json"),
        derived: aporia_agent::check::from_journal(&read("journal.jsonl"))
            .expect("a verdict")
            .to_json(),
        _workdir: workdir,
    }
}

fn state(ended: &Ended) -> &str {
    let check = ended
        .summary
        .get("plan")
        .and_then(|plan| plan.get("change_check"));
    assert_eq!(
        check,
        Some(&ended.derived),
        "the engine and the journal give one verdict"
    );
    check
        .and_then(|check| check.get("state"))
        .and_then(Json::as_str)
        .expect("a verdict on the change")
}

#[test]
fn a_claim_the_record_contradicts_does_not_close_and_the_report_says_failing() {
    let Some(python) = python() else {
        eprintln!("skipped: this machine has no python interpreter");
        return;
    };
    let ended = after_the_plan(
        python,
        vec![
            write(RUN_15),
            experiment(python),
            finish(&[]),
            finish(&["the change breaks experiment.py's import and I could not repair it"]),
        ],
    );
    // The write itself said what it broke, before anything ran.
    assert!(
        ended
            .journal
            .contains("no longer defines names that are still used")
            && ended.journal.contains("`exact_integral` (experiment.py:"),
        "{}",
        ended.journal
    );
    // The first close was refused with the failure's own words; the admitted one was accepted.
    assert!(
        ended.journal.contains("the investigation is not closed"),
        "{}",
        ended.journal
    );
    assert!(
        ended
            .journal
            .contains("ImportError: cannot import name 'exact_integral'")
    );
    assert_eq!(ended.journal.matches("\"kind\":\"delivery\"").count(), 1);
    // And whatever the model's summary claims, the host's verdict is what a person reads first.
    assert_eq!(state(&ended), "failing");
    let verdict = ended
        .report
        .find("Checked by the host: FAILING")
        .expect("the report's verdict");
    assert!(verdict < ended.report.find(CLAIM).expect("the model's words"));
    assert!(
        ended
            .stdout
            .contains("changes, checked by the host: FAILING"),
        "{}",
        ended.stdout
    );
    assert_eq!(
        ended.code,
        Some(Exit::Suspicious.code()),
        "a failing change is not a clean ending"
    );
}

#[test]
fn an_edit_of_one_passage_leaves_the_rest_and_closes_once_it_ran_clean() {
    let Some(python) = python() else {
        eprintln!("skipped: this machine has no python interpreter");
        return;
    };
    let edit = |old: &str, new: &str| {
        (
            "edit_file",
            vec![
                ("path", Json::text("rule.py")),
                ("old_text", Json::text(old)),
                ("new_text", Json::text(new)),
            ],
        )
    };
    let ended = after_the_plan(
        python,
        vec![
            edit("range(len(samples)):", "range(len(samples) - 1):"),
            // Nothing has run since the edit, so this is refused.
            finish(&[]),
            experiment(python),
            finish(&[]),
        ],
    );
    assert!(
        ended.journal.contains("nothing has been run since"),
        "{}",
        ended.journal
    );
    assert!(
        !ended.journal.contains("no longer defines"),
        "one passage changed, no name was lost"
    );
    assert_eq!(state(&ended), "ran_clean");
    assert!(
        ended.report.contains("exited 0 the last time it ran"),
        "{}",
        ended.report
    );
    // The error now falls as the grid is refined: the fix is real, and it was measured.
    assert!(ended.journal.contains("0.0104166666"), "{}", ended.journal);
    assert_eq!(ended.code, Some(Exit::Clean.code()), "{}", ended.stdout);
}

#[test]
fn a_change_that_is_put_back_closes_without_ceremony() {
    let Some(python) = python() else {
        eprintln!("skipped: this machine has no python interpreter");
        return;
    };
    let ended = after_the_plan(
        python,
        vec![
            write(RUN_15),
            experiment(python),
            ("revert_file", vec![("path", Json::text("rule.py"))]),
            finish(&[]),
        ],
    );
    assert!(
        !ended.journal.contains("the investigation is not closed"),
        "{}",
        ended.journal
    );
    assert_eq!(state(&ended), "unchanged");
    assert_eq!(ended.code, Some(Exit::Clean.code()));
}

#[test]
fn a_record_made_before_the_check_existed_is_judged_by_the_same_rule() {
    // Run 15 itself, as it was committed: its report has no verdict, and its journal is enough for one.
    let record = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../documentation/evidence/live-model/qwen3-4b-run15");
    let ran = aporia(&[
        "agent".to_string(),
        "report".to_string(),
        record.display().to_string(),
    ]);
    assert_eq!(ran.code, Some(Exit::Clean.code()), "{}", ran.stderr);
    assert!(
        ran.stdout.contains("changes, checked by the host: FAILING")
            && ran
                .stdout
                .contains("ImportError: cannot import name 'exact_integral'"),
        "{}",
        ran.stdout
    );
}

#[test]
fn a_right_fix_with_a_test_nobody_ran_is_not_reported_as_clean() {
    // Run 22, as committed: the rule is fixed and was measured, and the test the model added raises a
    // `NameError` that no one saw, because nothing ran it.
    let record = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../documentation/evidence/live-model/qwen3-30b-run22");
    let ran = aporia(&[
        "agent".to_string(),
        "report".to_string(),
        record.display().to_string(),
    ]);
    assert!(
        ran.stdout
            .contains("changes, checked by the host: TEST NOT RUN: `tests/test_rule.py`"),
        "{}",
        ran.stdout
    );
}

#[test]
fn the_record_of_the_blind_run_verifies_and_its_fix_ran_clean() {
    let record = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../documentation/evidence/live-model/qwen3-30b-run25");
    let ran = aporia(&[
        "agent".to_string(),
        "report".to_string(),
        record.display().to_string(),
    ]);
    for said in [
        "outcome completed",
        "verified journal chain",
        "every program run after the last change exited 0",
        "all 1 recorded edit(s) match the files on disk",
    ] {
        assert!(ran.stdout.contains(said), "{said}: {}", ran.stdout);
    }
    // What makes it a blind run: the project it was given does not name its defect.
    let journal = std::fs::read_to_string(record.join("journal.jsonl")).expect("journal");
    let before_the_plan = journal
        .split("\"kind\":\"plan.")
        .next()
        .expect("a beginning")
        .to_lowercase();
    for word in ["the defect", "closing segment", "wrap"] {
        assert!(!before_the_plan.contains(word), "{word}");
    }
}

#[test]
fn the_record_of_the_second_blind_run_verifies_across_its_resume() {
    let record = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../documentation/evidence/live-model/qwen3-30b-run26");
    let ran = aporia(&[
        "agent".to_string(),
        "report".to_string(),
        record.display().to_string(),
    ]);
    for said in [
        "outcome completed",
        "verified journal chain",
        "every program run after the last change exited 0",
        "all 2 recorded edit(s) match the files on disk",
    ] {
        assert!(ran.stdout.contains(said), "{said}: {}", ran.stdout);
    }
    let journal = std::fs::read_to_string(record.join("journal.jsonl")).expect("journal");
    assert_eq!(journal.matches("\"kind\":\"session.resumed\"").count(), 1);
    assert_eq!(
        journal.matches("\"kind\":\"approval.requested\"").count(),
        1
    );
}

#[test]
fn the_same_check_may_be_run_after_every_change_however_often_it_failed() {
    let Some(python) = python() else {
        eprintln!("skipped: this machine has no python interpreter");
        return;
    };
    // The check fails twice on two different mistakes; the third change is right. The host refuses an exact
    // call that failed twice, and must not refuse this one: it is the run `finish` asks for.
    let ended = after_the_plan(
        python,
        vec![
            write("raise SystemExit(3)\n"),
            experiment(python),
            finish(&[]),
            write("raise SystemExit(4)\n"),
            experiment(python),
            finish(&[]),
            write(
                &std::fs::read_to_string(demo().join("rule.py"))
                    .expect("rule")
                    .replace("range(len(samples)):", "range(len(samples) - 1):"),
            ),
            experiment(python),
            finish(&[]),
        ],
    );
    assert!(
        !ended.journal.contains("already failed"),
        "{}",
        ended.journal
    );
    assert_eq!(state(&ended), "ran_clean");
    assert_eq!(ended.journal.matches("\"kind\":\"delivery\"").count(), 1);
}
