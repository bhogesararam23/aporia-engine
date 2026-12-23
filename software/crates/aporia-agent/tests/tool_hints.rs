//! What a model learns from its file reads: a failed read names the way out, and paging past the end is
//! an empty page, not an error.
//! A real model (#87) was handed the project's path on the command line, wrote it in front of every
//! file name, and repeated the same failing read until its turns were gone, because "is not a file"
//! gave it nothing to change. The errors now say that paths are relative to the workspace root and, when
//! there is one clear candidate, which file was meant.

use aporia_agent::provider::ToolCall;
use aporia_agent::tools::files::register;
use aporia_agent::tools::{Registry, ToolContext, ToolResult, dispatch};
use aporia_sandbox::Sandbox;
use std::fs;
use std::sync::atomic::AtomicBool;

mod common;
use common::Temp;

fn read(name: &str, files: &[&str]) -> ToolResult {
    let source = Temp::new("hint-src");
    for file in files {
        let path = source.0.join(file);
        fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        fs::write(path, b"x = 1\n").expect("file");
    }
    let workspace = Temp::new("hint-ws");
    let (sandbox, _) = Sandbox::create(&source.0, &workspace.0.join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    register(&mut registry).expect("register");
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, &source.0, &instrument, None, &cancel);
    dispatch(
        &registry,
        &mut context,
        &ToolCall {
            id: "call-1".to_string(),
            name: "read_file".to_string(),
            arguments: format!("{{\"path\":\"{name}\"}}"),
        },
    )
}

fn failure_text(result: &ToolResult) -> String {
    format!("{result:?}")
}

#[test]
fn the_project_path_in_front_of_a_workspace_file_is_corrected() {
    let result = read(
        "examples/agent-demo/rule.py",
        &["rule.py", "tests/test_rule.py"],
    );
    let text = failure_text(&result);
    assert!(text.contains("not a file in the workspace"), "{text}");
    assert!(text.contains("relative to the workspace root"), "{text}");
    assert!(text.contains("Did you mean `rule.py`?"), "{text}");
}

#[test]
fn the_longest_matching_workspace_path_is_the_suggestion() {
    let result = read(
        "project/tests/test_rule.py",
        &["rule.py", "tests/test_rule.py", "test_rule.py"],
    );
    assert!(failure_text(&result).contains("Did you mean `tests/test_rule.py`?"));
}

#[test]
fn a_bare_name_that_is_in_a_subdirectory_is_found_when_it_is_the_only_one() {
    assert!(
        failure_text(&read("rule.py", &["src/rule.py"])).contains("Did you mean `src/rule.py`?")
    );
    // Two candidates: no guess is better than a wrong one.
    let ambiguous = failure_text(&read("rule.py", &["a/rule.py", "b/rule.py"]));
    assert!(!ambiguous.contains("Did you mean"), "{ambiguous}");
    assert!(
        ambiguous.contains("relative to the workspace root"),
        "{ambiguous}"
    );
}

#[test]
fn a_directory_is_said_to_be_one_and_a_missing_file_is_still_just_missing() {
    let directory = failure_text(&read("tests", &["tests/test_rule.py"]));
    assert!(directory.contains("is a directory"), "{directory}");
    let missing = failure_text(&read("nothing.py", &["rule.py"]));
    assert!(missing.contains("not a file in the workspace"), "{missing}");
    assert!(!missing.contains("Did you mean"), "{missing}");
}

#[test]
fn a_file_that_exists_is_read_without_comment() {
    let result = read("rule.py", &["rule.py"]);
    assert!(!failure_text(&result).contains("not a file"), "{result:?}");
}

#[test]
fn reading_past_the_end_of_a_file_is_an_empty_page_that_says_where_the_file_ends() {
    // #87: a real model paged to the end and then asked for the next range nine times, because past the
    // end was an error it did not understand. Paging expects an empty page.
    let source = Temp::new("page-src");
    fs::write(source.0.join("rule.py"), "a = 1\nb = 2\nc = 3\n").expect("file");
    let workspace = Temp::new("page-ws");
    let (sandbox, _) = Sandbox::create(&source.0, &workspace.0.join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    register(&mut registry).expect("register");
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, &source.0, &instrument, None, &cancel);
    let mut ask = |start: u32| {
        dispatch(
            &registry,
            &mut context,
            &ToolCall {
                id: "c".to_string(),
                name: "read_file_range".to_string(),
                arguments: format!(
                    "{{\"path\":\"rule.py\",\"start_line\":{start},\"end_line\":{}}}",
                    start + 9
                ),
            },
        )
    };
    let inside = ask(1);
    assert!(inside.is_ok(), "{inside:?}");
    assert!(format!("{inside:?}").contains("3: c = 3"));
    let past = ask(4);
    assert!(past.is_ok(), "past the end must not be a failure: {past:?}");
    let text = format!("{past:?}");
    assert!(text.contains("end of file"), "{text}");
    assert!(text.contains("has 3 lines"), "{text}");
    assert!(
        !text.contains("1: a = 1"),
        "an empty page contains no lines: {text}"
    );
}

#[test]
fn an_unknown_field_error_names_the_fields_the_object_does_take() {
    // #87: a real model sent `text` in a plan's gap and was told only that it was unknown, so it had
    // nothing to correct. The error lists what is accepted.
    let fields = vec![("text".to_string(), aporia_store::Json::text("x"))];
    let error = aporia_agent::json::only(&fields, &["id", "title", "why"]).expect_err("unknown");
    assert!(error.contains("unknown field `text`"), "{error}");
    assert!(error.contains("id, title, why"), "{error}");
    assert!(
        aporia_agent::json::only(
            &[("id".to_string(), aporia_store::Json::text("x"))],
            &["id"]
        )
        .is_ok()
    );
}

#[test]
fn a_missing_result_file_says_where_a_commands_output_is() {
    let source = Temp::new("hint-src");
    fs::write(source.0.join("experiment.py"), b"print(1)\n").expect("file");
    let workspace = Temp::new("hint-ws");
    let (sandbox, _) = Sandbox::create(&source.0, &workspace.0.join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    aporia_agent::tools::results::register(&mut registry).expect("register");
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, &source.0, &instrument, None, &cancel);
    let result = dispatch(
        &registry,
        &mut context,
        &ToolCall {
            id: "call-1".to_string(),
            name: "read_results".to_string(),
            arguments: r#"{"path":"experiment.py.output"}"#.to_string(),
        },
    );
    let text = failure_text(&result);
    assert!(text.contains("not a file in the workspace"), "{text}");
    assert!(
        text.contains("that `run_command` call's own result"),
        "{text}"
    );
}
