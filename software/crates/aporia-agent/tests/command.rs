//! The command tool: what the model may run, where, and what it learns when it fails.
//!
//! The fixture binary is copied into a temporary directory and reached by a bare program name
//! through PATH, so the tests exercise the same rule the tool enforces: the program is a bare
//! name, the host approves it, and the path to it is not the model's business.

use aporia_agent::provider::ToolCall;
use aporia_agent::scope::Scope;
use aporia_agent::tools::command::register;
use aporia_agent::tools::result::ErrorClass;
use aporia_agent::tools::{Registry, ToolContext, ToolResult, dispatch};
use aporia_sandbox::Sandbox;
use aporia_store::Json;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

mod common;
use common::Temp;

/// A directory holding the fixture under a bare name, reachable through PATH.
fn program_dir(temp: &Temp) -> PathBuf {
    let dir = temp.path().join("bin");
    fs::create_dir_all(&dir).expect("bin");
    let name = if cfg!(windows) {
        "agent-fixture.exe"
    } else {
        "agent-fixture"
    };
    let fixture = env!("CARGO_BIN_EXE_agent-fixture");
    // A copy would be written by this thread while another test's `fork` can inherit the open write
    // descriptor, and `exec` of a file something still has open for writing fails with ETXTBSY
    // ("Text file busy"). A link has no writer, so on Unix the program is reached through one.
    #[cfg(unix)]
    std::os::unix::fs::symlink(fixture, dir.join(name)).expect("link the fixture");
    #[cfg(not(unix))]
    fs::copy(fixture, dir.join(name)).expect("copy the fixture");
    dir
}

fn fixture() -> (Temp, Temp, Sandbox, PathBuf) {
    let source = Temp::new("src");
    fs::create_dir_all(source.0.join("work")).expect("dir");
    fs::write(source.0.join("work/input.txt"), b"data\n").expect("file");
    let workspace = Temp::new("ws");
    let (sandbox, _) = Sandbox::create(&source.0, &workspace.0.join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    (source, workspace, sandbox, instrument)
}

fn scope(program: &str) -> Scope {
    Scope {
        allow_exec: vec![program.to_string()],
        allow_write: true,
        allow_network: false,
        network_hosts: Vec::new(),
        max_turns: 8,
        max_tool_calls: 16,
        timeout_ms: 60_000,
    }
}

fn run(
    sandbox: &Sandbox,
    source: &Path,
    instrument: &Path,
    scope: Option<&Scope>,
    arguments: &str,
) -> ToolResult {
    let mut registry = Registry::new();
    register(&mut registry).expect("register");
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(sandbox, source, instrument, scope, &cancel);
    let call = ToolCall {
        id: "call-1".to_string(),
        name: "run_command".to_string(),
        arguments: arguments.to_string(),
    };
    dispatch(&registry, &mut context, &call)
}

/// An argv that runs the fixture by bare name, with PATH pointing at it. `extra` adds another
/// top-level field to the arguments object.
fn command_json(
    program: &str,
    bin: &Path,
    arguments: &[&str],
    env: &[(&str, &str)],
    extra: &str,
) -> String {
    let mut items = vec![format!("\"{program}\"")];
    for argument in arguments {
        items.push(format!("\"{argument}\""));
    }
    let mut variables = vec![format!(
        "\"PATH\":\"{}\"",
        bin.to_string_lossy().replace('\\', "/")
    )];
    for (name, value) in env {
        variables.push(format!("\"{name}\":\"{value}\""));
    }
    format!(
        "{{\"argv\":[{}],\"env\":{{{}}}{extra}}}",
        items.join(","),
        variables.join(",")
    )
}

fn argv(program: &str, bin: &Path, arguments: &[&str]) -> String {
    command_json(program, bin, arguments, &[], "")
}

#[test]
fn an_unapproved_program_is_denied_before_it_starts() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let failure = run(
        &sandbox,
        source.path(),
        &instrument,
        None,
        &argv("agent-fixture", &bin, &["echo", "hi"]),
    )
    .expect_err("no scope");
    assert_eq!(failure.class, ErrorClass::Denied);
}

#[test]
fn a_program_outside_the_approved_scope_is_denied() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("python");
    let failure = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &argv("agent-fixture", &bin, &["echo", "hi"]),
    )
    .expect_err("not approved");
    assert_eq!(failure.class, ErrorClass::Denied);
    assert!(
        failure.message.contains("not in the approved scope"),
        "{}",
        failure.message
    );
}

#[test]
fn a_successful_command_returns_its_output_and_duration() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("agent-fixture");
    let output = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &argv("agent-fixture", &bin, &["echo", "hello there"]),
    )
    .expect("ok");
    assert!(output.text.contains("hello there"), "{}", output.text);
    let fields = aporia_agent::json::fields(&output.data).expect("data");
    assert_eq!(aporia_agent::json::u64_value(fields, "exit_code"), Ok(0));
    assert!(aporia_agent::json::u64_value(fields, "duration_ms").is_ok());
    assert_eq!(
        aporia_agent::json::string(fields, "stdout_sha256").map(str::len),
        Ok(64)
    );
}

#[test]
fn every_command_records_which_resource_limits_applied_and_never_overstates_it() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("agent-fixture");
    let output = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &argv("agent-fixture", &bin, &["echo", "hi"]),
    )
    .expect("ok");
    let limits = output
        .data
        .get("limits")
        .expect("the result records its limits");
    // Here the "instrument" is this test binary, which is not a launcher: the command ran, and the
    // record says no limit was applied rather than implying the usual ones were.
    #[cfg(unix)]
    {
        assert_eq!(
            limits.get("applied").and_then(Json::as_bool),
            Some(false),
            "{limits:?}"
        );
        let notes = limits.get("notes").and_then(Json::as_array).expect("notes");
        assert!(
            notes.iter().any(|note| note
                .as_str()
                .is_some_and(|text| text.contains("not a launcher"))),
            "{limits:?}"
        );
        assert!(
            limits
                .get("requested")
                .and_then(|r| r.get("cpu_seconds"))
                .is_some(),
            "the record names what was asked for: {limits:?}"
        );
    }
    // On Windows the host puts the command in a job object itself, with no launcher, and the record
    // is what the kernel read back: the limits a job can carry were applied, and it says so.
    #[cfg(windows)]
    {
        assert_eq!(
            limits.get("applied").and_then(Json::as_bool),
            Some(true),
            "{limits:?}"
        );
        let notes = limits.get("notes").and_then(Json::as_array).expect("notes");
        assert!(
            notes.iter().any(|note| {
                note.as_str().is_some_and(|text| {
                    text.contains("windows job object, read back from the kernel")
                })
            }),
            "{limits:?}"
        );
    }
}

#[test]
fn a_nonzero_exit_is_a_failure_with_the_streams_attached() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("agent-fixture");
    let failure = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &argv("agent-fixture", &bin, &["fail", "3"]),
    )
    .expect_err("exit 3");
    assert_eq!(failure.class, ErrorClass::Execution);
    assert!(failure.message.contains("exited 3"), "{}", failure.message);
    // Here no launcher is available, so no limit was applied; a failure's text says so, because the
    // text is what the record keeps.
    #[cfg(unix)]
    assert!(
        failure.message.contains("[limits: ") && failure.message.contains("NOT applied"),
        "{}",
        failure.message
    );
    let fields = aporia_agent::json::fields(&failure.data).expect("data");
    assert_eq!(aporia_agent::json::u64_value(fields, "exit_code"), Ok(3));
}

#[test]
fn a_declared_artefact_that_was_not_produced_is_reported() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("agent-fixture");
    let arguments = command_json(
        "agent-fixture",
        &bin,
        &["echo", "x"],
        &[],
        ",\"artifacts\":[\"out/result.json\"]",
    );
    let failure = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &arguments,
    )
    .expect_err("missing artefact");
    assert_eq!(failure.class, ErrorClass::NotFound);
}

#[test]
fn a_credential_shaped_variable_is_refused() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("agent-fixture");
    let arguments = command_json(
        "agent-fixture",
        &bin,
        &["echo", "x"],
        &[("OPENAI_API_KEY", "sk-x")],
        "",
    );
    let failure = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &arguments,
    )
    .expect_err("credential");
    assert_eq!(failure.class, ErrorClass::Denied);
}

#[test]
fn a_path_that_leaves_the_workspace_is_refused() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("agent-fixture");
    let arguments = command_json(
        "agent-fixture",
        &bin,
        &["echo", "x"],
        &[],
        ",\"cwd\":\"../elsewhere\"",
    );
    let failure = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &arguments,
    )
    .expect_err("escape");
    assert_eq!(failure.class, ErrorClass::Denied);
}

#[test]
fn a_command_runs_in_the_directory_it_names() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let approved = scope("agent-fixture");
    let output = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        &argv("agent-fixture", &bin, &["cwd"]),
    )
    .expect("ok");
    assert!(output.text.contains("copy"), "{}", output.text);
}

#[test]
fn the_schema_of_the_command_tool_is_what_the_model_is_offered() {
    let mut registry = Registry::new();
    register(&mut registry).expect("register");
    let schemas = registry.schemas();
    assert_eq!(schemas.len(), 1);
    assert_eq!(schemas[0].name, "run_command");
    let fields = aporia_agent::json::fields(&schemas[0].parameters).expect("schema");
    assert!(aporia_agent::json::field(fields, "required").is_some());
    let _ = Json::Null;
}

#[cfg(unix)]
#[test]
fn a_signal_kill_is_recorded_as_a_signal_and_never_as_exit_code_zero() {
    let (source, _workspace, sandbox, instrument) = fixture();
    let approved = scope("sh");
    let failure = run(
        &sandbox,
        source.path(),
        &instrument,
        Some(&approved),
        r#"{"argv":["sh","-c","kill -9 $$"]}"#,
    )
    .expect_err("killed by a signal");
    assert_eq!(failure.class, ErrorClass::Execution);
    assert!(
        failure
            .message
            .contains("was terminated by signal 9 (SIGKILL)"),
        "{}",
        failure.message
    );
    assert!(
        !failure.message.contains("exited -1"),
        "{}",
        failure.message
    );
    let fields = aporia_agent::json::fields(&failure.data).expect("data");
    assert!(
        matches!(
            aporia_agent::json::field(fields, "exit_code"),
            Some(Json::Null)
        ),
        "exit_code must be null, not 0: {:?}",
        failure.data
    );
    assert_eq!(aporia_agent::json::u64_value(fields, "signal"), Ok(9));
}

/// Run the fixture's `home` command, with `private` as the context's private HOME if given.
fn home_seen(private: Option<&Path>, model_env: &[(&str, &str)]) -> String {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let mut registry = Registry::new();
    register(&mut registry).expect("register");
    let cancel = AtomicBool::new(false);
    let allowed = scope("agent-fixture");
    let mut context = ToolContext::new(
        &sandbox,
        source.path(),
        &instrument,
        Some(&allowed),
        &cancel,
    );
    if let Some(home) = private {
        context = context.with_private_home(home.to_path_buf());
    }
    let call = ToolCall {
        id: "call-1".to_string(),
        name: "run_command".to_string(),
        arguments: command_json("agent-fixture", &bin, &["home"], model_env, ""),
    };
    dispatch(&registry, &mut context, &call)
        .expect("the command runs")
        .text
}

#[cfg(unix)]
#[test]
fn a_private_home_is_what_the_program_sees_and_it_starts_empty() {
    let home = Temp::new("home");
    let text = home_seen(Some(home.path()), &[]);
    let shown = format!("home {} entries 0", home.path().display());
    assert!(text.contains(&shown), "{text}");
}

#[cfg(unix)]
#[test]
fn the_model_cannot_name_a_different_home_over_a_private_one() {
    let home = Temp::new("home");
    let text = home_seen(Some(home.path()), &[("HOME", "/root")]);
    assert!(
        text.contains(&format!("home {} ", home.path().display())),
        "{text}"
    );
}

#[cfg(unix)]
#[test]
fn without_a_private_home_the_program_inherits_the_users_home() {
    let Some(real) = std::env::var_os("HOME") else {
        return;
    };
    let text = home_seen(None, &[]);
    assert!(
        text.contains(&format!("home {} ", real.to_string_lossy())),
        "{text}"
    );
}

#[test]
fn a_program_gets_no_longer_than_the_session_has_left_and_the_model_is_told_what_to_do() {
    let (source, workspace, sandbox, instrument) = fixture();
    let bin = program_dir(&workspace);
    let mut registry = Registry::new();
    register(&mut registry).expect("register");
    let cancel = AtomicBool::new(false);
    let approved = scope("agent-fixture");
    let wait = |left_ms: u64, timeout_ms: u64| {
        let mut context = ToolContext::new(
            &sandbox,
            source.path(),
            &instrument,
            Some(&approved),
            &cancel,
        )
        .with_deadline(std::time::Instant::now() + std::time::Duration::from_millis(left_ms));
        let call = ToolCall {
            id: "call-1".to_string(),
            name: "run_command".to_string(),
            arguments: command_json(
                "agent-fixture",
                &bin,
                &["sleep", "20000"],
                &[],
                &format!(",\"timeout_ms\":{timeout_ms}"),
            ),
        };
        dispatch(&registry, &mut context, &call)
            .expect_err("it sleeps for longer")
            .to_string()
    };
    let started = std::time::Instant::now();
    let out_of_time = wait(400, 600_000);
    assert!(started.elapsed().as_secs() < 10, "{out_of_time}");
    assert!(
        out_of_time.contains("no more time to give it"),
        "{out_of_time}"
    );
    let impatient = wait(600_000, 300);
    assert!(impatient.contains("longer `timeout_ms`"), "{impatient}");
}
