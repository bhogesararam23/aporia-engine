//! The editing lifecycle: a change lands in the workspace, the original is untouched, and the
//! change can be put back.

use aporia_agent::investigation::{FileChange, Investigation};
use aporia_agent::orchestrator::Delivery;
use aporia_agent::provider::ToolCall;
use aporia_agent::scope::{ApprovalRequest, Scope, ScopeLimits};
use aporia_agent::tools::context::Session;
use aporia_agent::tools::{Registry, ToolContext, dispatch, edit};
use aporia_sandbox::Sandbox;
use aporia_store::Json;
use std::fs;
use std::sync::atomic::AtomicBool;

mod common;
use common::Temp;

/// A session that keeps the changes and writes them down.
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
            allow_write: true,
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

fn call(name: &str, arguments: &str) -> ToolCall {
    ToolCall {
        id: "call-1".to_string(),
        name: name.to_string(),
        arguments: arguments.to_string(),
    }
}

#[test]
fn a_write_lands_in_the_workspace_and_the_original_is_untouched() {
    let source = Temp::new("src");
    fs::write(source.path().join("rule.py"), b"original\n").expect("file");
    let workspace = Temp::new("ws");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let scope = Scope {
        allow_exec: Vec::new(),
        allow_write: true,
        allow_network: false,
        network_hosts: Vec::new(),
        max_turns: 8,
        max_tool_calls: 16,
        timeout_ms: 60_000,
    };
    let mut registry = Registry::new();
    edit::register(&mut registry).expect("edit tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, Some(&scope), &cancel)
        .with_session(&mut session);

    let output = dispatch(
        &registry,
        &mut context,
        &call("write_file", r#"{"path":"rule.py","content":"changed\n"}"#),
    )
    .expect("write");
    assert!(output.text.contains("wrote rule.py"), "{}", output.text);

    let in_workspace = fs::read_to_string(workspace.path().join("copy/rule.py")).expect("read");
    assert_eq!(in_workspace, "changed\n");
    let in_source = fs::read_to_string(source.path().join("rule.py")).expect("read");
    assert_eq!(in_source, "original\n", "the original project was written");

    assert_eq!(session.investigation.changes.len(), 1);
    let change: &FileChange = &session.investigation.changes[0];
    assert_eq!(change.path, "rule.py");
    assert!(change.before.is_some());
    assert!(change.after.is_some());
    assert_ne!(change.before, change.after);
    assert!(
        session
            .events
            .iter()
            .any(|event| event.contains("change.applied"))
    );
}

#[test]
fn a_write_without_approved_write_permission_is_refused() {
    let source = Temp::new("src2");
    fs::write(source.path().join("rule.py"), b"original\n").expect("file");
    let workspace = Temp::new("ws2");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let mut registry = Registry::new();
    edit::register(&mut registry).expect("edit tools");
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, None, &cancel);
    let failure = dispatch(
        &registry,
        &mut context,
        &call("write_file", r#"{"path":"rule.py","content":"changed\n"}"#),
    )
    .expect_err("no write permission");
    assert_eq!(failure.class, aporia_agent::tools::ErrorClass::Denied);
    assert_eq!(
        fs::read_to_string(source.path().join("rule.py")).expect("read"),
        "original\n"
    );
}

#[test]
fn a_change_can_be_put_back_and_a_new_file_can_be_removed() {
    let source = Temp::new("src3");
    fs::write(source.path().join("rule.py"), b"original\n").expect("file");
    let workspace = Temp::new("ws3");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let scope = Scope {
        allow_exec: Vec::new(),
        allow_write: true,
        allow_network: false,
        network_hosts: Vec::new(),
        max_turns: 8,
        max_tool_calls: 16,
        timeout_ms: 60_000,
    };
    let mut registry = Registry::new();
    edit::register(&mut registry).expect("edit tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, Some(&scope), &cancel)
        .with_session(&mut session);

    dispatch(
        &registry,
        &mut context,
        &call("write_file", r#"{"path":"rule.py","content":"changed\n"}"#),
    )
    .expect("write");
    dispatch(
        &registry,
        &mut context,
        &call(
            "write_file",
            r#"{"path":"extra.txt","content":"new file\n"}"#,
        ),
    )
    .expect("create");
    dispatch(
        &registry,
        &mut context,
        &call("revert_file", r#"{"path":"rule.py"}"#),
    )
    .expect("revert");
    dispatch(
        &registry,
        &mut context,
        &call("revert_file", r#"{"path":"extra.txt"}"#),
    )
    .expect("remove the new file");

    assert_eq!(
        fs::read_to_string(workspace.path().join("copy/rule.py")).expect("read"),
        "original\n",
        "the file was not put back"
    );
    assert!(
        !workspace.path().join("copy/extra.txt").exists(),
        "the created file was not removed"
    );
    assert_eq!(session.investigation.changes.len(), 4);

    // The revert records the identity it replaced, not the identity it restored.
    let digest = |bytes: &[u8]| aporia_store::digest::sha256_hex(bytes);
    let revert = &session.investigation.changes[2];
    assert_eq!(revert.path, "rule.py");
    assert_eq!(
        revert.before.as_deref(),
        Some(digest(b"changed\n").as_str())
    );
    assert_eq!(
        revert.after.as_deref(),
        Some(digest(b"original\n").as_str())
    );
    let removal = &session.investigation.changes[3];
    assert_eq!(removal.path, "extra.txt");
    assert_eq!(
        removal.before.as_deref(),
        Some(digest(b"new file\n").as_str())
    );
    assert_eq!(removal.after, None);
}

#[test]
fn a_path_that_leaves_the_workspace_is_refused() {
    let source = Temp::new("src4");
    fs::write(source.path().join("rule.py"), b"original\n").expect("file");
    let workspace = Temp::new("ws4");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let scope = Scope {
        allow_exec: Vec::new(),
        allow_write: true,
        allow_network: false,
        network_hosts: Vec::new(),
        max_turns: 8,
        max_tool_calls: 16,
        timeout_ms: 60_000,
    };
    let mut registry = Registry::new();
    edit::register(&mut registry).expect("edit tools");
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, Some(&scope), &cancel);
    let failure = dispatch(
        &registry,
        &mut context,
        &call("write_file", r#"{"path":"../outside.py","content":"x"}"#),
    )
    .expect_err("escape");
    assert_eq!(failure.class, aporia_agent::tools::ErrorClass::Denied);
}

#[test]
fn a_write_never_consumes_a_project_file_that_looks_like_its_temporary() {
    let source = Temp::new("src-tmp");
    fs::write(source.path().join("rule.py"), b"original\n").expect("file");
    // Names the old implementation (`with_extension("aporia-tmp")`) would have written to and then
    // renamed away.
    fs::write(
        source.path().join("rule.aporia-tmp"),
        b"precious user data\n",
    )
    .expect("file");
    fs::write(source.path().join("notes"), b"no extension\n").expect("file");
    let workspace = Temp::new("ws-tmp");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let scope = Scope {
        allow_exec: Vec::new(),
        allow_write: true,
        allow_network: false,
        network_hosts: Vec::new(),
        max_turns: 8,
        max_tool_calls: 16,
        timeout_ms: 60_000,
    };
    let mut registry = Registry::new();
    edit::register(&mut registry).expect("edit tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, Some(&scope), &cancel)
        .with_session(&mut session);

    for path in ["rule.py", "notes"] {
        dispatch(
            &registry,
            &mut context,
            &call(
                "write_file",
                &format!(r#"{{"path":"{path}","content":"changed\n"}}"#),
            ),
        )
        .expect("write");
    }

    let copy = workspace.path().join("copy");
    assert_eq!(
        fs::read_to_string(copy.join("rule.aporia-tmp")).expect("the neighbour survives"),
        "precious user data\n"
    );
    assert_eq!(
        fs::read_to_string(copy.join("rule.py")).expect("read"),
        "changed\n"
    );
    assert_eq!(
        fs::read_to_string(copy.join("notes")).expect("read"),
        "changed\n"
    );
    let leftovers: Vec<String> = fs::read_dir(&copy)
        .expect("dir")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name.ends_with(".aporia-tmp") && name != "rule.aporia-tmp")
        .collect();
    assert!(
        leftovers.is_empty(),
        "temporary files left behind: {leftovers:?}"
    );
    assert_eq!(session.investigation.changes.len(), 2);
}

#[test]
fn the_hosts_note_about_text_it_left_out_is_never_written_to_a_file() {
    let source = Temp::new("src");
    fs::write(source.path().join("rule.py"), b"original\n").expect("file");
    let workspace = Temp::new("ws");
    let (sandbox, _) =
        Sandbox::create(source.path(), &workspace.path().join("copy")).expect("sandbox");
    let instrument = std::env::current_exe().expect("exe");
    let scope = Scope {
        allow_exec: Vec::new(),
        allow_write: true,
        allow_network: false,
        network_hosts: Vec::new(),
        max_turns: 8,
        max_tool_calls: 16,
        timeout_ms: 60_000,
    };
    let mut registry = Registry::new();
    edit::register(&mut registry).expect("edit tools");
    let mut session = TestSession {
        investigation: Investigation::default(),
        events: Vec::new(),
    };
    let cancel = AtomicBool::new(false);
    let mut context = ToolContext::new(&sandbox, source.path(), &instrument, Some(&scope), &cancel)
        .with_session(&mut session);

    let note = aporia_agent::context::ARGUMENT_NOTICE;
    for (tool, arguments) in [
        (
            "write_file",
            format!(r#"{{"path":"rule.py","content":"orig\n{note}"}}"#),
        ),
        (
            "edit_file",
            format!(r#"{{"path":"rule.py","old_text":"original","new_text":"{note}"}}"#),
        ),
    ] {
        let refused = dispatch(&registry, &mut context, &call(tool, &arguments)).expect_err(tool);
        assert!(
            refused.message.contains("host's note"),
            "{}",
            refused.message
        );
    }
    let kept = fs::read_to_string(workspace.path().join("copy/rule.py")).expect("read");
    assert_eq!(kept, "original\n");
}
