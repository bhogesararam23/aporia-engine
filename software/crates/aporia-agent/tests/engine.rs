//! The iterative loop, driven by a scripted provider through the real registry.
//!
//! The script is not a transcript of a report: it is a sequence of tool calls that the engine
//! validates, dispatches, records and answers. The assertions are about what the record contains
//! afterwards -- the findings, the approvals, the scope that was actually in force, the failures
//! the model was shown.

use aporia_agent::engine::{Engine, EngineConfig, Outcome, Wait};
use aporia_agent::provider::scripted::ScriptedProvider;
use aporia_agent::provider::{ModelResponse, ToolCall};
use aporia_agent::scope::Decision;
use aporia_agent::tools::control;
use aporia_agent::tools::{Registry, command, files, instrument, results};
use std::fs;
use std::path::PathBuf;

mod common;
use common::Temp;

fn call(id: &str, name: &str, arguments: &str) -> ToolCall {
    ToolCall {
        id: id.to_string(),
        name: name.to_string(),
        arguments: arguments.to_string(),
    }
}

fn registry() -> Registry {
    let mut registry = Registry::new();
    control::register(&mut registry).expect("control tools");
    files::register(&mut registry).expect("file tools");
    command::register(&mut registry).expect("command tool");
    instrument::register(&mut registry).expect("instrument tool");
    results::register(&mut registry).expect("result tools");
    registry
}

fn project() -> Temp {
    let source = Temp::new("project");
    fs::write(
        source.0.join("notes.md"),
        b"# notes\nthe rule may be biased\n",
    )
    .expect("file");
    source
}

fn engine_for(
    source: &Temp,
    workdir: &Temp,
    responses: Vec<ModelResponse>,
    allow_exec: Vec<String>,
) -> Engine {
    engine_with_turns(source, workdir, responses, allow_exec, 16)
}

/// The same, with a turn budget of its own. A plan falls due after a third of the budget (at least six
/// turns), so a test that is about something other than the plan deadline and reads for longer than that
/// gives itself a budget in which it is not yet due.
fn engine_with_turns(
    source: &Temp,
    workdir: &Temp,
    responses: Vec<ModelResponse>,
    allow_exec: Vec<String>,
    max_turns: usize,
) -> Engine {
    let provider = ScriptedProvider::from_responses(responses);
    let config = EngineConfig {
        source: source.0.clone(),
        objective: "find out whether the rule is biased".to_string(),
        provider: Box::new(provider),
        allow_exec,
        allow_write: false,
        max_turns,
        max_tool_calls: 64,
        total_timeout_ms: 120_000,
        workdir: workdir.0.clone(),
        instrument: std::env::current_exe().expect("exe"),
        private_home: false,
        isolation: aporia_agent::isolation::IsolationConfig::degraded(),
        context_limit: aporia_agent::context::CONTEXT_LIMIT,
        include_files: Vec::new(),
    };
    Engine::start(
        config,
        Box::new(aporia_agent::engine::AutoApprove),
        registry(),
    )
    .expect("engine")
}

/// Run the engine until it ends; the auto controller decides every approval, so `resume` returns
/// only when the investigation is over.
fn run_to_end(engine: &mut Engine) -> Outcome {
    match engine.resume().expect("resume") {
        Wait::Done(outcome) => outcome,
        Wait::Approval(request) => panic!("the auto controller should have decided: {request:?}"),
    }
}

fn plan_call() -> ToolCall {
    call(
        "call-plan",
        "propose_plan",
        r#"{"objective":"find out whether the rule is biased","gaps":[{"id":"G1","title":"no measurement of the bias","priority":"high","why":"the bias is unmeasured","condition":"an error estimate exists but no study","evidence":["F1"]}],"tasks":[{"id":"T1","title":"read the notes","question":"what does the project say?","gap_ids":["G1"],"depends_on":[],"method":"read the file","expected_evidence":"the notes","success_criteria":"the notes are read","estimated_cost":"a second","risk":"none"}],"scope":{"allow_exec":[],"allow_write":false,"max_turns":8,"max_tool_calls":16,"timeout_ms":60000},"success_criteria":"the bias is characterised"}"#,
    )
}

#[test]
fn the_loop_reads_proposes_records_and_finishes() {
    let source = project();
    let workdir = Temp::new("work");
    let responses = vec![
        ModelResponse::calls(vec![call(
            "call-read",
            "read_file",
            r#"{"path":"notes.md"}"#,
        )]),
        ModelResponse::calls(vec![plan_call()]),
        ModelResponse::calls(vec![call(
            "call-finding",
            "record_finding",
            r#"{"kind":"observation","severity":"high","text":"the notes mention a possible bias","evidence":["F1"],"uncertainty":"the magnitude is unknown"}"#,
        )]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"the rule may be biased","next_steps":["measure the bias"],"unresolved":["how large the bias is"]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    let outcome = run_to_end(&mut engine);
    assert_eq!(outcome, Outcome::Completed);

    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    assert_eq!(records.len(), 1, "one investigation directory");
    let root = &records[0];

    let investigation = engine.investigation();
    assert_eq!(investigation.findings.len(), 1);
    assert_eq!(
        investigation.findings[0].text,
        "the notes mention a possible bias"
    );
    assert_eq!(investigation.approved_version, Some(1));
    assert!(investigation.scope.is_some());

    // The record on disk holds the report and the manifest.
    let report = fs::read_to_string(root.join("report.md")).expect("report");
    assert!(report.contains("the notes mention a possible bias"));
    let summary = fs::read_to_string(root.join("investigation.json")).expect("summary");
    assert!(summary.contains("\"schema\": 2"));
    let manifest = fs::read_to_string(root.join("manifest.json")).expect("manifest");
    assert!(manifest.contains("\"outcome\": \"completed\""));
    let journal = fs::read_to_string(root.join("journal.jsonl")).expect("journal");
    assert!(journal.contains("\"kind\":\"plan.proposed\""));
    assert!(journal.contains("\"kind\":\"approval.decided\""));
    assert!(journal.contains("\"kind\":\"finding.recorded\""));
    assert!(journal.contains("\"kind\":\"delivery\""));
    let report = fs::read_to_string(root.join("report.md")).expect("report");
    assert!(report.contains("the notes mention a possible bias"));
    let summary = fs::read_to_string(root.join("investigation.json")).expect("summary");
    assert!(summary.contains("\"schema\": 2"));
    let manifest = fs::read_to_string(root.join("manifest.json")).expect("manifest");
    assert!(manifest.contains("\"outcome\": \"completed\""));
    let _ = root.join("workspace");
}

#[test]
fn a_plan_that_cites_unknown_evidence_is_refused_and_the_model_hears_why() {
    let source = project();
    let workdir = Temp::new("work2");
    let bad_plan = call(
        "call-bad-plan",
        "propose_plan",
        r#"{"objective":"x","gaps":[{"id":"G1","title":"t","priority":"high","why":"w","condition":"c","evidence":["F999"]}],"tasks":[{"id":"T1","title":"t","question":"q","gap_ids":["G1"],"depends_on":[],"method":"m","expected_evidence":"e","success_criteria":"s","estimated_cost":"c","risk":"r"}],"scope":{"allow_exec":[],"allow_write":false,"max_turns":8,"max_tool_calls":16,"timeout_ms":60000},"success_criteria":"s"}"#,
    );
    let responses = vec![
        ModelResponse::calls(vec![bad_plan]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"nothing to do","next_steps":[],"unresolved":["the plan was refused"]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    run_to_end(&mut engine);
    assert!(
        engine.investigation().revisions.is_empty(),
        "a refused plan must not become a revision"
    );
}

#[test]
fn a_refusal_ends_the_investigation_without_running_anything() {
    let source = project();
    let workdir = Temp::new("work3");
    let provider = ScriptedProvider::from_responses(vec![ModelResponse::calls(vec![plan_call()])]);
    let config = EngineConfig {
        source: source.0.clone(),
        objective: "find out whether the rule is biased".to_string(),
        provider: Box::new(provider),
        allow_exec: Vec::new(),
        allow_write: false,
        max_turns: 8,
        max_tool_calls: 16,
        total_timeout_ms: 60_000,
        workdir: workdir.0.clone(),
        instrument: std::env::current_exe().expect("exe"),
        private_home: false,
        isolation: aporia_agent::isolation::IsolationConfig::degraded(),
        context_limit: aporia_agent::context::CONTEXT_LIMIT,
        include_files: Vec::new(),
    };
    let mut engine =
        Engine::start(config, Box::new(aporia_agent::engine::DenyAll), registry()).expect("engine");
    let outcome = match engine.resume().expect("resume") {
        Wait::Done(outcome) => outcome,
        Wait::Approval(_) => panic!("the deny controller should have decided"),
    };
    assert_eq!(outcome, Outcome::Refused);
    assert!(engine.investigation().approved_version.is_none());
}

#[test]
fn an_unknown_tool_is_a_failure_the_model_sees() {
    let source = project();
    let workdir = Temp::new("work4");
    let responses = vec![
        ModelResponse::calls(vec![call("call-x", "no_such_tool", "{}")]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"stopped","next_steps":[],"unresolved":["the tool does not exist"]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    run_to_end(&mut engine);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    assert!(journal.contains("unknown_tool"), "{journal}");
}

/// A plan whose scope permits python, for the permission-expansion tests.
fn python_plan_call() -> ToolCall {
    let mut call = plan_call();
    call.arguments = call
        .arguments
        .replace("\"allow_exec\":[]", "\"allow_exec\":[\"python\"]");
    call
}

/// A controller that never decides: the test answers each approval itself.
struct Pause;

impl aporia_agent::engine::Controller for Pause {
    fn decide(&mut self, _request: &aporia_agent::scope::ApprovalRequest) -> Option<Decision> {
        None
    }
}

fn pausing_engine_for(
    source: &Temp,
    workdir: &Temp,
    responses: Vec<ModelResponse>,
    allow_exec: Vec<String>,
) -> Engine {
    pausing_engine_with(source, workdir, responses, allow_exec, false)
}

fn pausing_engine_with(
    source: &Temp,
    workdir: &Temp,
    responses: Vec<ModelResponse>,
    allow_exec: Vec<String>,
    private_home: bool,
) -> Engine {
    let provider = ScriptedProvider::from_responses(responses);
    let config = EngineConfig {
        source: source.0.clone(),
        objective: "find out whether the rule is biased".to_string(),
        provider: Box::new(provider),
        allow_exec,
        allow_write: false,
        max_turns: 16,
        max_tool_calls: 32,
        total_timeout_ms: 120_000,
        workdir: workdir.0.clone(),
        instrument: std::env::current_exe().expect("exe"),
        private_home,
        isolation: aporia_agent::isolation::IsolationConfig::degraded(),
        context_limit: aporia_agent::context::CONTEXT_LIMIT,
        include_files: Vec::new(),
    };
    Engine::start(config, Box::new(Pause), registry()).expect("engine")
}

/// Every assistant tool call must have a tool result: a transcript a provider can continue.
fn assert_transcript_is_complete(engine: &Engine) {
    let messages = engine.transcript();
    for message in &messages {
        for call in &message.tool_calls {
            assert!(
                messages.iter().any(|other| {
                    other.role == aporia_agent::provider::Role::Tool
                        && other.tool_call_id.as_deref() == Some(call.id.as_str())
                }),
                "tool call {} has no tool result in the transcript",
                call.id
            );
        }
    }
}

#[test]
fn a_denied_program_raises_a_question_and_the_retry_runs_under_the_expanded_scope() {
    let source = project();
    let workdir = Temp::new("work7");
    let responses = vec![
        ModelResponse::calls(vec![python_plan_call()]),
        ModelResponse::calls(vec![call(
            "call-node-1",
            "run_command",
            r#"{"argv":["aporia-no-such-program","--version"]}"#,
        )]),
        ModelResponse::calls(vec![call(
            "call-node-2",
            "run_command",
            r#"{"argv":["aporia-no-such-program","--version"]}"#,
        )]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = pausing_engine_for(
        &source,
        &workdir,
        responses,
        vec!["python".to_string(), "aporia-no-such-program".to_string()],
    );
    // The plan is approved.
    match engine.resume().expect("resume") {
        Wait::Approval(request) => {
            assert_eq!(request.kind, aporia_agent::scope::ApprovalKind::Plan);
            engine.decide(Decision::Approve).expect("decide");
        }
        other @ Wait::Done(_) => panic!("expected the plan approval, got {other:?}"),
    }
    // The unapproved program raises a scope question, and its denial is still delivered.
    match engine.resume().expect("resume") {
        Wait::Approval(request) => {
            assert_eq!(
                request.kind,
                aporia_agent::scope::ApprovalKind::ScopeExpansion
            );
            engine.decide(Decision::Approve).expect("decide");
        }
        other @ Wait::Done(_) => panic!("expected the scope question, got {other:?}"),
    }
    let outcome = run_to_end(&mut engine);
    assert_eq!(outcome, Outcome::Completed);
    assert!(
        engine
            .investigation()
            .scope
            .as_ref()
            .expect("scope")
            .permits_exec("aporia-no-such-program")
    );
    assert_transcript_is_complete(&engine);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    assert!(journal.contains("\"kind\":\"scope.expanded\""), "{journal}");
    assert!(journal.contains("\"kind\":\"host.note\""), "{journal}");
}

#[test]
fn refusing_one_program_does_not_end_the_investigation() {
    let source = project();
    let workdir = Temp::new("work8");
    let responses = vec![
        ModelResponse::calls(vec![python_plan_call()]),
        ModelResponse::calls(vec![call(
            "call-node-1",
            "run_command",
            r#"{"argv":["aporia-no-such-program","--version"]}"#,
        )]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"continued without the program","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = pausing_engine_for(
        &source,
        &workdir,
        responses,
        vec!["python".to_string(), "aporia-no-such-program".to_string()],
    );
    match engine.resume().expect("resume") {
        Wait::Approval(_) => engine.decide(Decision::Approve).expect("decide"),
        other @ Wait::Done(_) => panic!("expected the plan approval, got {other:?}"),
    }
    match engine.resume().expect("resume") {
        Wait::Approval(request) => {
            assert_eq!(
                request.kind,
                aporia_agent::scope::ApprovalKind::ScopeExpansion
            );
            engine.decide(Decision::Refuse).expect("decide");
        }
        other @ Wait::Done(_) => panic!("expected the scope question, got {other:?}"),
    }
    let outcome = run_to_end(&mut engine);
    assert_eq!(
        outcome,
        Outcome::Completed,
        "refusing one program must not refuse the investigation"
    );
    assert!(
        !engine
            .investigation()
            .scope
            .as_ref()
            .expect("scope")
            .permits_exec("aporia-no-such-program")
    );
    assert_transcript_is_complete(&engine);
}

#[test]
fn an_expansion_outside_the_ceiling_is_refused_and_the_model_hears_why() {
    let source = project();
    let workdir = Temp::new("work9");
    let responses = vec![
        ModelResponse::calls(vec![python_plan_call()]),
        ModelResponse::calls(vec![call(
            "call-node-1",
            "run_command",
            r#"{"argv":["aporia-no-such-program","--version"]}"#,
        )]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"the ceiling held","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    // The ceiling names python only: even an approval cannot grant the other program.
    let mut engine = pausing_engine_for(&source, &workdir, responses, vec!["python".to_string()]);
    match engine.resume().expect("resume") {
        Wait::Approval(_) => engine.decide(Decision::Approve).expect("decide"),
        other @ Wait::Done(_) => panic!("expected the plan approval, got {other:?}"),
    }
    match engine.resume().expect("resume") {
        Wait::Approval(_) => engine.decide(Decision::Approve).expect("decide"),
        other @ Wait::Done(_) => panic!("expected the scope question, got {other:?}"),
    }
    let outcome = run_to_end(&mut engine);
    assert_eq!(outcome, Outcome::Completed);
    assert!(
        !engine
            .investigation()
            .scope
            .as_ref()
            .expect("scope")
            .permits_exec("aporia-no-such-program")
    );
    assert_transcript_is_complete(&engine);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    assert!(
        journal.contains("\"kind\":\"approval.outside_the_ceiling\""),
        "{journal}"
    );
    assert!(
        !journal.contains("\"kind\":\"scope.expanded\""),
        "{journal}"
    );
}

#[test]
fn an_approval_decides_the_version_it_names_not_the_first_undecided() {
    let source = project();
    let workdir = Temp::new("work6");
    let mut second = plan_call();
    second.id = "call-plan-2".to_string();
    second.arguments = second.arguments.replace(
        "find out whether the rule is biased",
        "find out whether the rule is biased, revised",
    );
    let responses = vec![
        // Two proposals in one turn: the second request is the one the person sees.
        ModelResponse::calls(vec![plan_call(), second]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    let outcome = run_to_end(&mut engine);
    assert_eq!(outcome, Outcome::Completed);
    let investigation = engine.investigation();
    assert_eq!(investigation.revisions.len(), 2);
    assert_eq!(
        investigation.approved_version,
        Some(2),
        "the approval named version 2; version 1 must not be approved"
    );
    assert_eq!(investigation.revisions[0].decision, None);
    assert_eq!(investigation.revisions[1].decision, Some(Decision::Approve));
}

#[test]
fn the_journal_carries_the_users_words_and_whole_arguments() {
    let source = project();
    let workdir = Temp::new("work10");
    let long_tail = "z".repeat(5000);
    let arguments = format!(r#"{{"note":"{long_tail}"}}"#);
    let responses = vec![
        ModelResponse::calls(vec![call("call-long", "no_such_tool", &arguments)]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    engine
        .say("please also check the boundary case")
        .expect("say");
    run_to_end(&mut engine);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    assert!(
        journal.contains("please also check the boundary case"),
        "the user's words are not in the record"
    );
    assert!(
        journal.contains(&long_tail),
        "the arguments were truncated in the record; a resume could not re-run the call"
    );
}

#[test]
fn every_step_leaves_a_checkpoint_and_pause_records_itself() {
    let source = project();
    let workdir = Temp::new("work11");
    let responses = vec![ModelResponse::calls(vec![plan_call()])];
    let mut engine = pausing_engine_for(&source, &workdir, responses, Vec::new());
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let root = &records[0];

    // Start already wrote one.
    let state = aporia_agent::read_checkpoint(root)
        .expect("read")
        .expect("checkpoint after start");
    assert_eq!(state.status, aporia_agent::SessionStatus::Active);
    assert_eq!(state.turns, 0);

    match engine.resume().expect("resume") {
        Wait::Approval(_) => {}
        other @ Wait::Done(_) => panic!("expected the plan approval, got {other:?}"),
    }
    let state = aporia_agent::read_checkpoint(root)
        .expect("read")
        .expect("checkpoint after the turn");
    assert_eq!(state.turns, 1);
    assert_eq!(state.plan_version, 1);
    assert_eq!(state.approved_version, 0);

    engine.pause().expect("pause");
    assert_eq!(engine.status(), aporia_agent::SessionStatus::Paused);
    let state = aporia_agent::read_checkpoint(root)
        .expect("read")
        .expect("checkpoint after pause");
    assert_eq!(state.status, aporia_agent::SessionStatus::Paused);
    let journal = fs::read_to_string(root.join("journal.jsonl")).expect("journal");
    assert!(journal.contains("\"kind\":\"session.paused\""), "{journal}");
}

#[test]
fn a_finished_session_leaves_a_terminal_checkpoint() {
    let source = project();
    let workdir = Temp::new("work12");
    let responses = vec![
        ModelResponse::calls(vec![plan_call()]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    run_to_end(&mut engine);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let state = aporia_agent::read_checkpoint(&records[0])
        .expect("read")
        .expect("terminal checkpoint");
    assert_eq!(state.status, aporia_agent::SessionStatus::Completed);
    assert_eq!(state.phase, aporia_agent::Phase::Finished);
    assert_eq!(state.approved_version, 1);
    assert!(state.turns >= 2);
}

#[test]
fn a_long_investigation_keeps_its_conversation_bounded() {
    let source = Temp::new("bigsrc");
    fs::write(source.path().join("big.txt"), "line\n".repeat(6000)).expect("file");
    let workdir = Temp::new("bigwork");
    // Two tools in turn, so that neither is withheld for being called on every turn.
    let mut responses: Vec<ModelResponse> = (0..24)
        .map(|n| {
            let (tool, arguments) = if n % 2 == 0 {
                ("read_file", r#"{"path":"big.txt"}"#)
            } else {
                ("search_text", r#"{"query":"line"}"#)
            };
            ModelResponse::calls(vec![call(&format!("call-read-{n}"), tool, arguments)])
        })
        .collect();
    responses.push(ModelResponse::calls(vec![call(
        "call-finish",
        "finish",
        r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
    )]));
    let mut engine = engine_with_turns(&source, &workdir, responses, Vec::new(), 100);
    let outcome = run_to_end(&mut engine);
    assert_eq!(outcome, Outcome::Completed);
    let total: usize = engine
        .transcript()
        .iter()
        .map(|message| message.content.len())
        .sum();
    assert!(
        total <= aporia_agent::context::CONTEXT_LIMIT + 2000,
        "the conversation grew to {total} bytes"
    );
    assert!(
        engine
            .transcript()
            .iter()
            .any(|message| message.content.contains("elided from the conversation")),
        "no output was elided although the limit was passed"
    );
    // The journal still holds the full outputs: the record is not pruned.
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    assert!(journal.len() > total, "the journal was pruned too");
}

#[test]
fn a_third_identical_failing_call_is_refused_with_guidance() {
    let source = project();
    let workdir = Temp::new("work13");
    let bad =
        |id: &str| ModelResponse::calls(vec![call(id, "no_such_tool", r#"{"same":"arguments"}"#)]);
    let responses = vec![
        bad("call-a"),
        bad("call-b"),
        bad("call-c"),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"stopped repeating","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    let outcome = run_to_end(&mut engine);
    assert_eq!(outcome, Outcome::Completed);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    // The first two attempts ran and failed as unknown tools; the third was refused as a
    // repetition, with guidance instead of another identical failure.
    assert_eq!(
        journal.matches("\"class\":\"unknown_tool\"").count(),
        2,
        "{journal}"
    );
    assert!(
        journal.contains("already failed 2 times"),
        "the repetition guard did not fire: {journal}"
    );
}

/// The journal text of the only record in `workdir`.
fn only_journal(workdir: &Temp) -> String {
    let record = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    fs::read_to_string(record.join("journal.jsonl")).expect("journal")
}

#[test]
fn a_path_reported_missing_twice_is_refused_even_when_the_other_arguments_change() {
    // Seen with a real model (#87): the same wrong path re-read with a different line range each time,
    // so no two calls were identical and the exact-repeat guard never fired.
    let source = project();
    let workdir = Temp::new("work-missing");
    let read = |id: &str, start: u32| {
        ModelResponse::calls(vec![call(
            id,
            "read_file_range",
            &format!(
                r#"{{"path":"examples/demo/notes.md","start_line":{start},"end_line":{}}}"#,
                start + 5
            ),
        )])
    };
    let responses = vec![
        read("a", 1),
        read("b", 10),
        read("c", 20),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"gave up on that path","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    // The first two were attempted and failed for real; the third was not made.
    assert_eq!(
        journal.matches("\"class\":\"not_found\"").count(),
        3,
        "{journal}"
    );
    assert!(
        journal.contains("was reported missing 2 times already"),
        "the per-path guard did not fire: {journal}"
    );
    assert!(
        journal.contains("Did you mean `notes.md`?"),
        "the first errors still name the file: {journal}"
    );
}

#[test]
fn a_path_that_was_missing_and_is_then_found_is_read_normally() {
    let source = project();
    let workdir = Temp::new("work-found");
    let responses = vec![
        ModelResponse::calls(vec![call("a", "read_file", r#"{"path":"later.md"}"#)]),
        ModelResponse::calls(vec![call("b", "read_file", r#"{"path":"later.md"}"#)]),
        // The model then reads the file that does exist; the guard on `later.md` must not touch it.
        ModelResponse::calls(vec![call("c", "read_file", r#"{"path":"notes.md"}"#)]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"read the real file","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    assert_eq!(
        journal.matches("\"class\":\"not_found\"").count(),
        2,
        "{journal}"
    );
    assert!(!journal.contains("was reported missing"), "{journal}");
    assert!(
        journal.contains("the rule may be biased"),
        "the real file was read: {journal}"
    );
}

#[test]
fn a_model_that_calls_one_tool_turn_after_turn_is_told_to_use_what_it_has() {
    // #87: a real model paged past the end of a file and carried on asking, each call valid and each
    // answer true, so no per-call check could see it. The host notices the pattern across turns.
    let source = project();
    let workdir = Temp::new("work-stall");
    let mut responses: Vec<ModelResponse> = (0..7)
        .map(|n| {
            ModelResponse::calls(vec![call(
                &format!("read-{n}"),
                "read_file_range",
                &format!(
                    r#"{{"path":"notes.md","start_line":{},"end_line":{}}}"#,
                    1 + n,
                    2 + n
                ),
            )])
        })
        .collect();
    responses.push(ModelResponse::calls(vec![call(
        "call-finish",
        "finish",
        r#"{"summary":"stopped paging","next_steps":[],"unresolved":[]}"#,
    )]));
    let mut engine = engine_with_turns(&source, &workdir, responses, Vec::new(), 64);
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    assert_eq!(
        journal.matches("Progress notice:").count(),
        1,
        "told once for one stretch: {journal}"
    );
    assert!(
        journal.contains("all called `read_file_range`"),
        "{journal}"
    );
}

#[test]
fn a_tool_a_model_will_not_stop_calling_is_withheld_from_its_next_request() {
    // The notice at six turns is advice; at eight the tool list itself changes. Checked where it matters:
    // in the tools each recorded model request offered.
    let source = project();
    let workdir = Temp::new("work-withheld");
    let mut responses: Vec<ModelResponse> = (0..9)
        .map(|n| {
            ModelResponse::calls(vec![call(
                &format!("read-{n}"),
                "read_file_range",
                &format!(
                    r#"{{"path":"notes.md","start_line":{},"end_line":{}}}"#,
                    1 + n,
                    2 + n
                ),
            )])
        })
        .collect();
    // The ninth call is made against a list without the tool, so the model cannot have been offered it;
    // what it answers then is a different call.
    responses.push(ModelResponse::calls(vec![call(
        "call-list",
        "list_files",
        "{}",
    )]));
    responses.push(ModelResponse::calls(vec![call(
        "call-finish",
        "finish",
        r#"{"summary":"moved on","next_steps":[],"unresolved":[]}"#,
    )]));
    let mut engine = engine_with_turns(&source, &workdir, responses, Vec::new(), 64);
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    let offered: Vec<Vec<String>> = journal
        .lines()
        .filter(|line| line.contains("\"kind\":\"model.request\""))
        .map(|line| {
            let event = aporia_store::Json::parse(line).expect("event");
            event
                .get("payload")
                .and_then(|payload| payload.get("tools"))
                .and_then(aporia_store::Json::as_array)
                .expect("tools")
                .iter()
                .filter_map(|tool| tool.as_str().map(str::to_string))
                .collect()
        })
        .collect();
    // Requests 1 to 8 offer the tool (the streak is still being counted); the ninth does not.
    assert!(
        offered[..8]
            .iter()
            .all(|tools| tools.contains(&"read_file_range".to_string()))
    );
    assert!(
        !offered[8].contains(&"read_file_range".to_string()),
        "the ninth request still offered the tool: {:?}",
        offered[8]
    );
    // Having made a different call, the model is offered it again.
    assert!(
        offered[10].contains(&"read_file_range".to_string()),
        "{:?}",
        offered[10]
    );
}

/// The tools each recorded model request offered, in order.
fn offered_tools(journal: &str) -> Vec<Vec<String>> {
    journal
        .lines()
        .filter(|line| line.contains("\"kind\":\"model.request\""))
        .map(|line| {
            let event = aporia_store::Json::parse(line).expect("event");
            event
                .get("payload")
                .and_then(|payload| payload.get("tools"))
                .and_then(aporia_store::Json::as_array)
                .expect("tools")
                .iter()
                .filter_map(|tool| tool.as_str().map(str::to_string))
                .collect()
        })
        .collect()
}

#[test]
fn a_model_that_only_looks_is_told_a_plan_is_due_and_then_offered_only_what_moves_it_forward() {
    // #87: a 4B and a 30B model read and searched for their whole budget and never proposed a plan,
    // alternating tools so that no repeated-tool check saw it. After six turns of tools and no plan
    // attempt every tool but the plan's own is left out, once told why, and returned when a plan is attempted.
    let source = project();
    let workdir = Temp::new("work-plan-due");
    let looking = [
        "read_file",
        "search_text",
        "list_files",
        "read_file_range",
        "search_files",
        "read_file",
    ];
    let mut responses: Vec<ModelResponse> = looking
        .iter()
        .enumerate()
        .map(|(n, tool)| {
            let arguments = match *tool {
                "read_file" => r#"{"path":"notes.md"}"#.to_string(),
                "search_text" => r#"{"query":"rule"}"#.to_string(),
                "read_file_range" => {
                    r#"{"path":"notes.md","start_line":1,"end_line":2}"#.to_string()
                }
                "search_files" => r#"{"query":"notes"}"#.to_string(),
                _ => "{}".to_string(),
            };
            ModelResponse::calls(vec![call(&format!("look-{n}"), tool, &arguments)])
        })
        .collect();
    // The seventh request is made without the looking tools; the model answers with a refused plan.
    responses.push(ModelResponse::calls(vec![call(
        "plan-1",
        "propose_plan",
        "{}",
    )]));
    responses.push(ModelResponse::calls(vec![call(
        "call-finish",
        "finish",
        r#"{"summary":"planned badly","next_steps":[],"unresolved":[]}"#,
    )]));
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    let offered = offered_tools(&journal);
    for (index, tools) in offered[..6].iter().enumerate() {
        assert!(
            tools.contains(&"read_file".to_string()),
            "request {index}: {tools:?}"
        );
    }
    let seventh = &offered[6];
    for offered_tool in seventh {
        assert!(
            aporia_agent::context::PLAN_PHASE_TOOLS.contains(&offered_tool.as_str()),
            "{offered_tool} is offered while a plan is overdue: {seventh:?}"
        );
    }
    for moving in ["propose_plan", "record_finding", "finish"] {
        assert!(
            seventh.contains(&moving.to_string()),
            "{moving} missing: {seventh:?}"
        );
    }
    assert_eq!(
        journal.matches("Planning notice:").count(),
        1,
        "told once: {journal}"
    );
    // A plan attempted, refused as it was, gives the looking tools back so the model can correct it.
    assert!(
        offered[7].contains(&"read_file".to_string()),
        "{:?}",
        offered[7]
    );
}

#[test]
fn a_call_to_a_tool_that_was_left_out_is_refused_and_not_run() {
    // A server that does not build a grammar from the tool list can be sent the call anyway: "withheld"
    // must mean refused, with the way forward, or it is only advice.
    let source = project();
    let workdir = Temp::new("work-left-out");
    let looking = [
        "read_file",
        "search_text",
        "list_files",
        "read_file_range",
        "search_files",
        "read_file",
    ];
    let mut responses: Vec<ModelResponse> = looking
        .iter()
        .enumerate()
        .map(|(n, tool)| {
            let arguments = match *tool {
                "read_file" => r#"{"path":"notes.md"}"#,
                "search_text" => r#"{"query":"rule"}"#,
                "read_file_range" => r#"{"path":"notes.md","start_line":1,"end_line":2}"#,
                "search_files" => r#"{"query":"notes"}"#,
                _ => "{}",
            };
            ModelResponse::calls(vec![call(&format!("look-{n}"), tool, arguments)])
        })
        .collect();
    // The seventh turn is made while a plan is overdue, and it calls a looking tool anyway.
    responses.push(ModelResponse::calls(vec![call(
        "again",
        "read_file",
        r#"{"path":"notes.md"}"#,
    )]));
    responses.push(ModelResponse::calls(vec![call(
        "call-finish",
        "finish",
        r#"{"summary":"stopped","next_steps":[],"unresolved":[]}"#,
    )]));
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    assert!(
        journal.contains("`read_file` is not offered this turn: a plan is overdue"),
        "{journal}"
    );
    // It was refused, not run: the journal has six completed reads of notes.md or fewer, and the
    // seventh call's result is the refusal.
    let refused_at = journal.find("is not offered this turn").expect("refusal");
    let before = &journal[..refused_at];
    assert_eq!(
        before.matches("\"name\":\"read_file\",\"ok\":true").count(),
        2,
        "{before}"
    );
}

#[test]
fn a_model_that_sends_one_empty_plan_and_goes_back_to_looking_is_forced_again() {
    let source = project();
    let workdir = Temp::new("work-rearm");
    let looking = [
        "read_file",
        "search_text",
        "list_files",
        "read_file_range",
        "search_files",
        "read_file",
    ];
    let step = |n: usize, tool: &str| {
        let arguments = match tool {
            "read_file" => r#"{"path":"notes.md"}"#,
            "search_text" => r#"{"query":"rule"}"#,
            "read_file_range" => r#"{"path":"notes.md","start_line":1,"end_line":2}"#,
            "search_files" => r#"{"query":"notes"}"#,
            _ => "{}",
        };
        ModelResponse::calls(vec![call(&format!("c-{n}"), tool, arguments)])
    };
    let mut responses: Vec<ModelResponse> = Vec::new();
    for (n, tool) in looking.iter().enumerate() {
        responses.push(step(n, tool));
    }
    responses.push(ModelResponse::calls(vec![call(
        "plan-1",
        "propose_plan",
        "{}",
    )]));
    for (n, tool) in looking.iter().enumerate() {
        responses.push(step(100 + n, tool));
    }
    responses.push(ModelResponse::calls(vec![call(
        "call-finish",
        "finish",
        r#"{"summary":"gave up","next_steps":[],"unresolved":[]}"#,
    )]));
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    assert_eq!(
        journal.matches("Planning notice:").count(),
        2,
        "told once for each stretch: {journal}"
    );
    let offered = offered_tools(&journal);
    // Requests 0..=5 offer everything, 6 is limited, 7 (after the refused attempt) offers everything,
    // and 8..=12 still do; the one after six more turns of looking is limited again.
    assert!(offered[6].len() < offered[0].len());
    assert!(offered[7].contains(&"read_file".to_string()));
    assert!(offered[12].contains(&"read_file".to_string()));
    assert!(
        !offered[13].contains(&"read_file".to_string()),
        "{:?}",
        offered[13]
    );
}

#[test]
fn a_finding_whose_numbers_are_in_no_cited_evidence_is_recorded_flagged_and_the_model_is_told() {
    // #129: a real model wrote "a constant error of -0.5 per step" under real citations that contain no
    // such number. The finding is kept (a derived number is legitimate) but the quantity is flagged in the
    // record and the report, and the model is told once.
    let source = project();
    let workdir = Temp::new("work-grounding");
    let responses = vec![
        ModelResponse::calls(vec![call("r", "read_file", r#"{"path":"notes.md"}"#)]),
        ModelResponse::calls(vec![call(
            "f1",
            "record_finding",
            r#"{"kind":"observation","severity":"high","text":"the notes show a constant error of -0.5 per step","evidence":["I1"],"uncertainty":"one file"}"#,
        )]),
        // A finding with no quantity, and one whose quantity is in the evidence, are not flagged.
        ModelResponse::calls(vec![call(
            "f2",
            "record_finding",
            r#"{"kind":"observation","severity":"info","text":"the notes say the rule may be biased","evidence":["I1"],"uncertainty":"one file"}"#,
        )]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let journal = only_journal(&workdir);
    assert!(
        journal.contains("\"unverified_quantities\":[\"-0.5\"]"),
        "the flagged quantity is recorded with the finding: {journal}"
    );
    assert_eq!(
        journal.matches("unverified_quantities").count(),
        1,
        "only the first finding is flagged: {journal}"
    );
    assert!(
        journal.contains("appear in none of the evidence it cites: -0.5"),
        "the model is told: {journal}"
    );
    let record = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    let report = fs::read_to_string(record.join("report.md")).expect("report");
    assert!(
        report.contains("NOT FOUND IN THE CITED EVIDENCE: -0.5"),
        "{report}"
    );
}

#[test]
fn a_nearly_spent_budget_tells_the_model_to_converge_once() {
    let source = project();
    let workdir = Temp::new("work14");
    let responses = vec![
        ModelResponse::calls(vec![call("c1", "read_file", r#"{"path":"notes.md"}"#)]),
        ModelResponse::calls(vec![call("c2", "read_file", r#"{"path":"notes.md"}"#)]),
        ModelResponse::calls(vec![call("c3", "read_file", r#"{"path":"notes.md"}"#)]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"converged","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let provider = ScriptedProvider::from_responses(responses);
    let config = EngineConfig {
        source: source.0.clone(),
        objective: "find out whether the rule is biased".to_string(),
        provider: Box::new(provider),
        allow_exec: Vec::new(),
        allow_write: false,
        max_turns: 4,
        max_tool_calls: 32,
        total_timeout_ms: 120_000,
        workdir: workdir.0.clone(),
        instrument: std::env::current_exe().expect("exe"),
        private_home: false,
        isolation: aporia_agent::isolation::IsolationConfig::degraded(),
        context_limit: aporia_agent::context::CONTEXT_LIMIT,
        include_files: Vec::new(),
    };
    let mut engine = Engine::start(
        config,
        Box::new(aporia_agent::engine::AutoApprove),
        registry(),
    )
    .expect("engine");
    let outcome = run_to_end(&mut engine);
    assert_eq!(outcome, Outcome::Completed);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    assert_eq!(
        journal.matches("Budget notice:").count(),
        1,
        "the convergence notice fired more than once: {journal}"
    );
}

#[test]
fn a_decision_made_by_the_host_is_recorded_with_its_kind() {
    let source = project();
    let workdir = Temp::new("work5");
    let responses = vec![
        ModelResponse::calls(vec![plan_call()]),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    run_to_end(&mut engine);
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    assert!(journal.contains("\"kind\":\"approval.requested\""));
    assert!(journal.contains("\"decision\":\"approve\""));
    let _ = Decision::Approve;
}

#[test]
fn a_provider_failure_keeps_its_own_reason_in_the_record() {
    let source = project();
    let workdir = Temp::new("work");
    // No responses at all: the scripted provider fails on the first request, the way an endpoint
    // that refuses or returns an error would.
    let mut engine = engine_for(&source, &workdir, Vec::new(), Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Failed);
    let reason = engine.failure().expect("a failed session says why");
    assert!(
        reason.starts_with("the provider did not answer: ") && reason.len() > 30,
        "the provider's own error must be kept, got `{reason}`"
    );
    let journal = fs::read_to_string(
        fs::read_dir(workdir.path())
            .expect("workdir")
            .filter_map(Result::ok)
            .map(|entry| entry.path().join("journal.jsonl"))
            .find(|path| path.exists())
            .expect("a journal"),
    )
    .expect("journal text");
    assert!(
        journal.contains("the provider did not answer: "),
        "the journal's session.finished carries the reason"
    );
}

fn plan_approval_detail(private_home: bool) -> (String, String) {
    let source = project();
    let workdir = Temp::new("work-home");
    let responses = vec![ModelResponse::calls(vec![python_plan_call()])];
    let mut engine = pausing_engine_with(
        &source,
        &workdir,
        responses,
        vec!["python".to_string()],
        private_home,
    );
    let detail = match engine.resume().expect("resume") {
        Wait::Approval(request) => request.detail.to_pretty(),
        other @ Wait::Done(_) => panic!("expected the plan approval, got {other:?}"),
    };
    let records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    let journal = fs::read_to_string(records[0].join("journal.jsonl")).expect("journal");
    (detail, journal)
}

#[test]
fn the_plan_approval_shows_what_a_child_program_will_inherit() {
    let (detail, journal) = plan_approval_detail(false);
    assert!(detail.contains("\"child_environment\""), "{detail}");
    for name in aporia_sandbox::minimal_environment() {
        assert!(
            detail.contains(&format!("\"{name}\"")),
            "{name} in {detail}"
        );
    }
    assert!(detail.contains("\"home\": \"yours\""), "{detail}");
    assert!(
        detail.contains("\"isolation\": \"isolation DEGRADED BY PERMISSION"),
        "the approval says how programs will be confined: {detail}"
    );
    assert!(journal.contains("\"private_home\":false"), "{journal}");
}

#[test]
fn a_private_home_is_shown_at_approval_and_recorded_for_a_resume() {
    let (detail, journal) = plan_approval_detail(true);
    assert!(detail.contains("\"home\": \"private\""), "{detail}");
    assert!(journal.contains("\"private_home\":true"), "{journal}");
}

#[test]
fn a_server_that_never_returns_a_call_ends_the_session_and_says_what_it_returned() {
    let source = project();
    let workdir = Temp::new("work-silent");
    let text = || ModelResponse {
        content: Some("functions.list_files:".to_string()),
        tool_calls: Vec::new(),
        cut: None,
    };
    // Five silent replies, a call, then six: only an unbroken run counts.
    let mut responses: Vec<ModelResponse> = (0..5).map(|_| text()).collect();
    responses.push(ModelResponse::calls(vec![call("c-1", "list_files", "{}")]));
    responses.extend((0..8).map(|_| text()));
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Failed);
    let reason = engine.failure().expect("a reason").to_string();
    assert!(
        reason.contains("`functions.list_files:`") && reason.contains("--jinja"),
        "{reason}"
    );
    let journal = only_journal(&workdir);
    assert_eq!(
        journal.matches("\"kind\":\"model.request\"").count(),
        12,
        "it stopped at the sixth"
    );
}

#[test]
fn the_same_unsupported_number_is_mentioned_once_however_often_it_is_recorded() {
    // Run 22: told each time to record a corrected finding, a careful model recorded five.
    let source = project();
    let workdir = Temp::new("work-once");
    let finding = |id: &str| {
        ModelResponse::calls(vec![call(
            id,
            "record_finding",
            r#"{"kind":"observation","severity":"high","text":"an error of -0.75 per step","evidence":["I1"],"uncertainty":"one file"}"#,
        )])
    };
    let responses = vec![
        ModelResponse::calls(vec![call("r", "read_file", r#"{"path":"notes.md"}"#)]),
        finding("f1"),
        finding("f2"),
        ModelResponse::calls(vec![call(
            "call-finish",
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )]),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    assert_eq!(run_to_end(&mut engine), Outcome::Completed);
    let investigation = engine.investigation();
    // Both carry the flag; the model heard about it once, and was not asked to record it again.
    assert!(
        investigation
            .findings
            .iter()
            .all(|finding| finding.unverified == ["-0.75"])
    );
    let journal = only_journal(&workdir);
    assert_eq!(
        journal.matches("The finding stands").count(),
        1,
        "{journal}"
    );
}

#[test]
fn a_file_that_was_taken_for_a_directory_is_not_called_missing() {
    // Live run 27: the model named a file where a directory was wanted, and the host then refused to let it
    // read that file, saying it did not exist.
    let source = project();
    let workdir = Temp::new("work-not-a-directory");
    let read = |id: &str, tool: &str, arguments: &str| {
        ModelResponse::calls(vec![call(id, tool, arguments)])
    };
    let responses = vec![
        read("a", "list_files", r#"{"path":"notes.md"}"#),
        read("b", "search_files", r#"{"path":"notes.md","pattern":"x"}"#),
        read("c", "read_file", r#"{"path":"notes.md"}"#),
        read("d", "read_file", r#"{"path":"late.md"}"#),
        read(
            "e",
            "read_file_range",
            r#"{"path":"late.md","start_line":1,"end_line":2}"#,
        ),
        read(
            "f",
            "read_file_range",
            r#"{"path":"late.md","start_line":1,"end_line":3}"#,
        ),
    ];
    let mut engine = engine_for(&source, &workdir, responses, Vec::new());
    while !only_journal(&workdir).contains("\"call\":\"e\",\"invocation\"") {
        engine.step().expect("a step");
    }
    // What a program of the project could have written in the meantime.
    fs::write(
        engine.record_root().join("workspace/late.md"),
        "made since\n",
    )
    .expect("file");
    let _ = run_to_end(&mut engine);

    let journal = only_journal(&workdir);
    assert!(journal.contains("is a file, not a directory"), "{journal}");
    assert!(journal.contains("the rule may be biased"), "{journal}");
    assert!(journal.contains("made since"), "{journal}");
    assert!(!journal.contains("was reported missing"), "{journal}");
}

#[cfg(unix)]
#[test]
fn a_plan_that_names_no_program_can_still_ask_for_one_and_an_unrun_script_shows_nothing() {
    // Live run 28: the plan's scope named no program although the session allowed one. The model wrote a
    // script, never ran it, and reported what it "shows", citing the call that wrote it.
    let source = project();
    let workdir = Temp::new("work-unrun");
    let one = |id: &str, tool: &str, arguments: &str| {
        ModelResponse::calls(vec![call(id, tool, arguments)])
    };
    let finding = |id: &str, cited: &str| {
        one(
            id,
            "record_finding",
            &format!(
                r#"{{"kind":"observation","severity":"info","text":"the script shows the rule is right","evidence":["{cited}"],"uncertainty":"low"}}"#
            ),
        )
    };
    let finish = |id: &str| {
        one(
            id,
            "finish",
            r#"{"summary":"done","next_steps":[],"unresolved":[]}"#,
        )
    };
    let mut plan = plan_call();
    plan.arguments = plan
        .arguments
        .replace("\"allow_write\":false", "\"allow_write\":true");
    let run = |id: &str| one(id, "run_command", r#"{"argv":["cat","check.txt"]}"#);
    let responses = vec![
        ModelResponse::calls(vec![plan]),
        one(
            "w",
            "write_file",
            r#"{"path":"check.txt","content":"measured\n"}"#,
        ),
        finding("f1", "I2"),
        finish("early"),
        run("r1"),
        run("r2"),
        finding("f2", "I6"),
        finish("late"),
    ];
    let config = EngineConfig {
        source: source.0.clone(),
        objective: "find out whether the rule is biased".to_string(),
        provider: Box::new(ScriptedProvider::from_responses(responses)),
        allow_exec: vec!["cat".to_string()],
        allow_write: true,
        max_turns: 16,
        max_tool_calls: 64,
        total_timeout_ms: 120_000,
        workdir: workdir.0.clone(),
        instrument: std::env::current_exe().expect("exe"),
        private_home: false,
        isolation: aporia_agent::isolation::IsolationConfig::degraded(),
        context_limit: aporia_agent::context::CONTEXT_LIMIT,
        include_files: Vec::new(),
    };
    let mut registry = registry();
    aporia_agent::tools::edit::register(&mut registry).expect("edit tools");
    let mut engine = Engine::start(
        config,
        Box::new(aporia_agent::engine::AutoApprove),
        registry,
    )
    .expect("engine");
    // A request for a program is handed to the caller first; the next step puts it to the controller.
    let mut asked = 0;
    let outcome = loop {
        match engine.resume().expect("resume") {
            Wait::Done(outcome) => break outcome,
            Wait::Approval(_) => asked += 1,
        }
    };
    assert_eq!((outcome, asked), (Outcome::Completed, 1));

    let journal = only_journal(&workdir);
    assert!(journal.contains("It named no program to run"), "{journal}");
    assert!(journal.contains("nothing has been run since"), "{journal}");
    assert!(journal.contains("\"scope.expanded\""), "{journal}");
    let findings = engine.investigation().findings.clone();
    assert_eq!(
        findings.iter().map(|f| f.own_change).collect::<Vec<_>>(),
        [true, false],
        "{findings:?}"
    );
    // The mark survives the record, and a finding without it is written as it always was.
    for finding in &findings {
        let json = finding.to_json();
        assert_eq!(
            json.to_pretty().contains("cites_only_own_change"),
            finding.own_change
        );
        assert_eq!(
            &aporia_agent::plan::Finding::from_json(&json).expect("finding"),
            finding
        );
    }
}

/// A server with a window of its own: a longer request is refused in llama.cpp's words, and counted.
struct SmallWindow {
    script: ScriptedProvider,
    window: usize,
    refused: std::rc::Rc<std::cell::Cell<usize>>,
}

impl aporia_agent::provider::ModelProvider for SmallWindow {
    fn complete(
        &mut self,
        request: &aporia_agent::provider::ModelRequest,
    ) -> Result<ModelResponse, aporia_agent::provider::ProviderError> {
        let held: usize = request.messages.iter().map(|m| m.content.len()).sum();
        if held > self.window {
            self.refused.set(self.refused.get() + 1);
            return Err(aporia_agent::provider::ProviderError::Status(
                400,
                "request (20717 tokens) exceeds the available context size (20480 tokens)".into(),
            ));
        }
        self.script.complete(request)
    }

    fn describe(&self) -> String {
        "a small window".to_string()
    }
}

#[test]
fn a_request_that_does_not_fit_the_window_is_shortened_and_sent_again() {
    // Live run 29 ended on this after an hour, with a limit that nobody could have known was too high.
    let source = project();
    for n in 1..=6 {
        fs::write(
            source.0.join(format!("big{n}.txt")),
            "some text\n".repeat(900),
        )
        .expect("file");
    }
    let workdir = Temp::new("work-window");
    let read = |n: usize| {
        ModelResponse::calls(vec![call(
            &format!("r{n}"),
            "read_file",
            &format!(r#"{{"path":"big{n}.txt"}}"#),
        )])
    };
    let refused = std::rc::Rc::new(std::cell::Cell::new(0));
    let server = |responses: Vec<ModelResponse>, window: usize| {
        Box::new(SmallWindow {
            script: ScriptedProvider::from_responses(responses),
            window,
            refused: refused.clone(),
        })
    };
    let config = |provider| EngineConfig {
        source: source.0.clone(),
        objective: "read".to_string(),
        provider,
        allow_exec: Vec::new(),
        allow_write: false,
        max_turns: 24,
        max_tool_calls: 64,
        total_timeout_ms: 120_000,
        workdir: workdir.0.clone(),
        instrument: std::env::current_exe().expect("exe"),
        private_home: false,
        isolation: aporia_agent::isolation::IsolationConfig::degraded(),
        context_limit: aporia_agent::context::CONTEXT_LIMIT,
        include_files: Vec::new(),
    };
    let approve = || Box::new(aporia_agent::engine::AutoApprove);
    let mut engine = Engine::start(
        config(server((1..=5).map(read).collect(), 40_000)),
        approve(),
        registry(),
    )
    .expect("engine");
    // It ends because the script does, with every file read, and not because of the window.
    assert_eq!(run_to_end(&mut engine), Outcome::Failed);
    assert!(engine.failure().expect("reason").contains("script"));
    assert!(refused.get() >= 1);
    let journal = only_journal(&workdir);
    assert!(journal.contains("\"context.shortened\""), "{journal}");
    let record = engine.record_root().to_path_buf();
    drop(engine);

    // A resume starts from the limit that fitted, so nothing is refused again.
    refused.set(0);
    let mut resumed = aporia_agent::resume::resume_session(
        aporia_agent::resume::ResumeConfig {
            record,
            provider: server(vec![read(6)], 40_000),
            instrument: std::env::current_exe().expect("exe"),
        },
        approve(),
        registry(),
    )
    .expect("resume");
    assert_eq!(run_to_end(&mut resumed), Outcome::Failed);
    assert_eq!(refused.get(), 0);

    // When there is nothing left to shorten the refusal stands, with what to do about it.
    let other = Temp::new("work-tiny");
    let mut tiny = config(server(vec![read(1)], 10));
    tiny.workdir.clone_from(&other.0);
    let mut engine = Engine::start(tiny, approve(), registry()).expect("engine");
    assert_eq!(run_to_end(&mut engine), Outcome::Failed);
    assert!(
        engine
            .failure()
            .expect("reason")
            .contains("--context-limit-kb")
    );
}

#[test]
fn a_reply_that_was_cut_off_is_not_run_and_the_model_is_told_once() {
    let source = project();
    let workdir = Temp::new("work-cut");
    let mut cut = ModelResponse::calls(vec![call("w", "read_file", r#"{"path":"notes.m"#)]);
    cut.content = Some("and again ".repeat(500));
    cut.cut = Some("after 5000 bytes it was repeating itself".to_string());
    let mut engine = engine_for(
        &source,
        &workdir,
        vec![
            cut,
            ModelResponse::calls(vec![call("r", "read_file", r#"{"path":"notes.md"}"#)]),
            ModelResponse::calls(vec![call("s", "read_file", r#"{"path":"notes.md"}"#)]),
        ],
        Vec::new(),
    );
    for _ in 0..3 {
        engine.step().expect("step");
    }
    let journal = fs::read_to_string(engine.record_root().join("journal.jsonl")).expect("journal");
    let of = |kind: &str| -> Vec<&str> {
        let kind = format!("\"kind\":\"{kind}\"");
        journal
            .lines()
            .filter(|line| line.contains(&kind))
            .collect()
    };
    let responses = of("model.response");
    assert!(responses[0].contains(r#""cut":"after 5000 bytes it was repeating itself""#));
    assert!(responses[0].len() > 5_000, "the record keeps all of it");
    assert!(!responses[1].contains("\"cut\""));
    let completed = of("tool.completed");
    assert!(
        completed[0].contains("the arguments are not JSON"),
        "{}",
        completed[0]
    );
    let notes: Vec<&str> = of("host.note")
        .into_iter()
        .filter(|note| note.contains("was cut off"))
        .collect();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("repeating itself"));
}

/// A server that writes for as long as it is given.
struct Endless;

impl aporia_agent::provider::ModelProvider for Endless {
    fn complete(
        &mut self,
        request: &aporia_agent::provider::ModelRequest,
    ) -> Result<ModelResponse, aporia_agent::provider::ProviderError> {
        self.complete_watched(request, &mut |_, _| {})
    }

    fn complete_watched(
        &mut self,
        _: &aporia_agent::provider::ModelRequest,
        watch: &mut aporia_agent::provider::Watch<'_>,
    ) -> Result<ModelResponse, aporia_agent::provider::ProviderError> {
        watch(7, "\u{e9}\u{e9}one");
        for n in 1..=9_u64 {
            watch(7 + n * 8_000, &"\u{e9}".repeat(4_000));
        }
        Err(aporia_agent::provider::ProviderError::Timeout)
    }

    fn describe(&self) -> String {
        "an endless server".to_string()
    }
}

#[test]
fn what_a_model_was_writing_when_its_time_was_over_is_in_the_record() {
    // The first run of the field trial lost 25 minutes to one reply, and nobody could say what was in it.
    let source = project();
    let workdir = Temp::new("work-unfinished");
    let config = EngineConfig {
        source: source.0.clone(),
        objective: "fix it".to_string(),
        provider: Box::new(Endless),
        allow_exec: Vec::new(),
        allow_write: false,
        max_turns: 16,
        max_tool_calls: 32,
        total_timeout_ms: 120_000,
        workdir: workdir.0.clone(),
        instrument: std::env::current_exe().expect("exe"),
        private_home: false,
        isolation: aporia_agent::isolation::IsolationConfig::degraded(),
        context_limit: aporia_agent::context::CONTEXT_LIMIT,
        include_files: Vec::new(),
    };
    let mut engine = Engine::start(
        config,
        Box::new(aporia_agent::engine::AutoApprove),
        registry(),
    )
    .expect("engine");
    assert_eq!(run_to_end(&mut engine), Outcome::Failed);
    let reason = engine.failure().expect("reason").to_string();
    assert!(
        reason.contains("72007 bytes") && reason.contains("model.unfinished"),
        "{reason}"
    );
    let journal = only_journal(&workdir);
    let line = journal
        .lines()
        .find(|line| line.contains("\"model.unfinished\""))
        .expect("the event");
    assert!(
        line.contains("\"bytes\":72007") && line.contains("\u{e9}\u{e9}one\u{e9}"),
        "{line}"
    );
    // The start is enough to see what it was; the record does not grow with the reply.
    assert!((32_000..34_000).contains(&line.len()), "{}", line.len());
}
