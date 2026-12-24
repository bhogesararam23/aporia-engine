//! The experiment backlog through the real control tools: what the model is told after an
//! update must be the state the record now holds, not the state before the update.

use aporia_agent::investigation::{ExperimentStatus, Investigation};
use aporia_agent::orchestrator::Delivery;
use aporia_agent::provider::ToolCall;
use aporia_agent::scope::{ApprovalRequest, ScopeLimits};
use aporia_agent::tools::context::Session;
use aporia_agent::tools::{Registry, ToolContext, control, dispatch};
use aporia_sandbox::Sandbox;
use aporia_store::Json;
use std::fs;
use std::sync::atomic::AtomicBool;

mod common;
use common::Temp;

struct TestSession {
    investigation: Investigation,
    events: Vec<String>,
}

impl Session for TestSession {
    fn investigation(&mut self) -> &mut Investigation {
        &mut self.investigation
    }

    fn journal(&mut self, kind: &str, payload: Json) -> Result<(), String> {
        self.events.push(format!("{kind} {}", payload.to_compact()));
        Ok(())
    }

    fn request_approval(&mut self, _request: ApprovalRequest) {}

    fn limits(&self) -> ScopeLimits {
        ScopeLimits {
            allow_exec: Vec::new(),
            allow_write: false,
            allow_network: false,
            max_turns: 8,
            max_tool_calls: 16,
            timeout_ms: 60_000,
        }
    }

    fn deliver(&mut self, _delivery: Delivery) -> bool {
        true
    }
}

fn call(id: &str, name: &str, arguments: &str) -> ToolCall {
    ToolCall {
        id: id.to_string(),
        name: name.to_string(),
        arguments: arguments.to_string(),
    }
}

const PROPOSAL: &str = r#"{
    "title": "measure the variance",
    "question": "how much does the result vary between seeds?",
    "reason": "only one seed was ever run",
    "evidence": ["I1"],
    "priority": "high",
    "methodology": "run the pipeline with five seeds",
    "variables": ["seed"],
    "dependencies": [],
    "required_data": [],
    "expected_outcomes": "a spread of results",
    "metrics": ["standard deviation"],
    "estimated_cost": "a minute",
    "success_criteria": "the spread is measured",
    "risks": "none"
}"#;

#[test]
fn an_update_reports_the_state_the_record_now_holds() {
    let source = Temp::new("src");
    fs::write(source.path().join("a.txt"), b"a").expect("file");
    let workspace = Temp::new("ws");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    control::register(&mut registry).expect("control tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    session.investigation.add_evidence("invocation", "a run");
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, None, &cancel)
        .with_session(&mut session);

    let output = dispatch(
        &registry,
        &mut context,
        &call("c1", "propose_experiment", PROPOSAL),
    )
    .expect("propose");
    assert!(output.text.contains("X1"), "{}", output.text);

    let output = dispatch(
        &registry,
        &mut context,
        &call(
            "c2",
            "update_experiment",
            r#"{"id":"X1","status":"running"}"#,
        ),
    )
    .expect("running");
    assert!(
        output.text.contains("is now running"),
        "the model was told the wrong status: {}",
        output.text
    );

    let output = dispatch(
        &registry,
        &mut context,
        &call(
            "c3",
            "update_experiment",
            r#"{"id":"X1","status":"completed","result":"the spread was 0.02 (I1)"}"#,
        ),
    )
    .expect("completed");
    assert!(
        output.text.contains("is now completed"),
        "the model was told the wrong status: {}",
        output.text
    );

    // A finished experiment keeps its outcome; the answer must say so, not echo the request.
    let output = dispatch(
        &registry,
        &mut context,
        &call(
            "c4",
            "update_experiment",
            r#"{"id":"X1","status":"proposed"}"#,
        ),
    )
    .expect("downgrade attempt");
    assert!(
        output.text.contains("is now completed"),
        "a kept outcome was reported as the requested downgrade: {}",
        output.text
    );
    assert_eq!(
        session.investigation.experiment("X1").expect("X1").status,
        ExperimentStatus::Completed
    );
    assert!(
        session
            .events
            .iter()
            .filter(|event| event.starts_with("experiment.changed"))
            .count()
            >= 4
    );
}

#[test]
fn a_finished_experiment_must_cite_recorded_evidence() {
    let source = Temp::new("src3");
    fs::write(source.path().join("a.txt"), b"a").expect("file");
    let workspace = Temp::new("ws3");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    control::register(&mut registry).expect("control tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    session.investigation.add_evidence("invocation", "a run");
    let cancel = AtomicBool::new(false);
    {
        let mut context = ToolContext::new(&sandbox, source.path(), &instrument, None, &cancel)
            .with_session(&mut session);
        dispatch(
            &registry,
            &mut context,
            &call("c1", "propose_experiment", PROPOSAL),
        )
        .expect("propose");

        // No result at all: completing is a claim, and a claim needs evidence.
        let failure = dispatch(
            &registry,
            &mut context,
            &call(
                "c2",
                "update_experiment",
                r#"{"id":"X1","status":"completed"}"#,
            ),
        )
        .expect_err("no result");
        assert_eq!(
            failure.class,
            aporia_agent::tools::ErrorClass::InvalidArguments
        );

        // It says where the id goes, and that there is no run to cite yet.
        assert!(
            failure.message.contains("inside the `result` text"),
            "{}",
            failure.message
        );
        assert!(
            failure.message.contains("No program has been run yet"),
            "{}",
            failure.message
        );

        // A result that cites nothing recorded is still not an outcome.
        let failure = dispatch(
            &registry,
            &mut context,
            &call(
                "c3",
                "update_experiment",
                r#"{"id":"X1","status":"completed","result":"it worked great (I999)"}"#,
            ),
        )
        .expect_err("unknown evidence");
        assert_eq!(
            failure.class,
            aporia_agent::tools::ErrorClass::InvalidArguments
        );
    }

    // The item is still a proposal: the refused updates changed nothing.
    assert_eq!(
        session.investigation.experiment("X1").expect("X1").status,
        ExperimentStatus::Proposed
    );

    // A grounded outcome is accepted, for every terminal status.
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, None, &cancel)
        .with_session(&mut session);
    for (id, status) in [
        ("c4", "completed"),
        ("c5", "failed"),
        ("c6", "inconclusive"),
    ] {
        dispatch(
            &registry,
            &mut context,
            &call(
                id,
                "update_experiment",
                &format!(r#"{{"id":"X1","status":"{status}","result":"the run showed it (I1)"}}"#),
            ),
        )
        .expect("grounded outcome");
    }
}

#[test]
fn an_update_of_an_unknown_experiment_is_a_not_found_failure() {
    let source = Temp::new("src2");
    fs::write(source.path().join("a.txt"), b"a").expect("file");
    let workspace = Temp::new("ws2");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    control::register(&mut registry).expect("control tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, None, &cancel)
        .with_session(&mut session);
    let failure = dispatch(
        &registry,
        &mut context,
        &call(
            "c1",
            "update_experiment",
            r#"{"id":"X9","status":"running"}"#,
        ),
    )
    .expect_err("unknown item");
    assert_eq!(failure.class, aporia_agent::tools::ErrorClass::NotFound);
}

#[test]
fn an_experiment_is_not_finished_by_the_writing_of_its_script() {
    let source = Temp::new("src-own");
    fs::write(source.path().join("a.txt"), b"a").expect("file");
    let workspace = Temp::new("ws-own");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    control::register(&mut registry).expect("control tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    session.investigation.add_evidence("invocation", "a run");
    let cancel = AtomicBool::new(false);
    {
        let mut context = ToolContext::new(&sandbox, source.path(), &instrument, None, &cancel)
            .with_session(&mut session);
        dispatch(
            &registry,
            &mut context,
            &call("c1", "propose_experiment", PROPOSAL),
        )
        .expect("propose");
    }

    // Writing a script is not a result either: it shows what the script says (live run 28).
    for (id, class) in [("I2", None), ("I3", Some("denied"))] {
        session
            .investigation
            .add_evidence("invocation", "write_file");
        let written = call(id, "write_file", "{}");
        session.investigation.completed(id, &written, class, "");
    }
    // The call that failed is an observation: it shows the failure.
    let own = |ids: &[&str]| session.investigation.only_own_changes(ids.iter().copied());
    assert_eq!(
        [own(&["I2"]), own(&["I3"]), own(&["I1", "I2"]), own(&[])],
        [true, false, false, false]
    );
    {
        let mut context = ToolContext::new(&sandbox, source.path(), &instrument, None, &cancel)
            .with_session(&mut session);
        let failure = dispatch(
            &registry,
            &mut context,
            &call(
                "c3b",
                "update_experiment",
                r#"{"id":"X1","status":"completed","result":"the script shows it [I2]"}"#,
            ),
        )
        .expect_err("only the model's own change");
        assert!(
            failure.message.contains("I2 is where you wrote something"),
            "{}",
            failure.message
        );
    }
    assert_eq!(
        session.investigation.experiment("X1").expect("X1").status,
        ExperimentStatus::Proposed
    );
}
