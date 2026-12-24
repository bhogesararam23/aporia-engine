//! What somebody meets who has just installed this: `aporia doctor` and `aporia demo`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Stdio};

mod common;
use common::{Temp, isolation_flags, view_expected};

fn aporia() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_aporia"));
    for name in ["APORIA_PROVIDER", "APORIA_MODEL", "APORIA_API_KEY_ENV"] {
        command.env_remove(name);
    }
    command.stdin(Stdio::null());
    command
}

/// A model server that lists one model and gives `message` as every reply.
fn server(message: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let address = listener.local_addr().expect("address");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.expect("connection");
            let mut request = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let read = stream.read(&mut chunk).expect("read");
                request.extend_from_slice(&chunk[..read]);
                let text = String::from_utf8_lossy(&request);
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length = head
                        .lines()
                        .find_map(|line| line.strip_prefix("Content-Length: "))
                        .map_or(0, |value| value.parse().expect("length"));
                    if read == 0 || body.len() >= length {
                        break;
                    }
                }
            }
            let body = if request.starts_with(b"GET /v1/models ") {
                r#"{"data":[{"id":"small"}]}"#.to_string()
            } else {
                format!(r#"{{"choices":[{{"message":{message},"finish_reason":"stop"}}]}}"#)
            };
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    format!("http://{address}/v1")
}

const CALLS: &str = r#"{"role":"assistant","content":null,"tool_calls":[{"id":"1","type":"function","function":{"name":"ready","arguments":"{\"word\":\"yes\"}"}}]}"#;
const CHATS: &str = r#"{"role":"assistant","content":"functions.ready: yes"}"#;

fn doctor(arguments: &[&str]) -> (Option<i32>, String) {
    let out = aporia()
        .arg("doctor")
        .args(arguments)
        .output()
        .expect("doctor");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn the_doctor_tells_a_model_that_calls_tools_from_one_that_talks_about_it() {
    let (code, shown) = doctor(&["--provider", &server(CALLS), "--model", "small"]);
    assert!(shown.contains("small answered with a tool call"), "{shown}");
    // Git is what every machine that runs these tests has; where a view is built, it runs in it.
    if view_expected() {
        assert_eq!(code, Some(0), "{shown}");
        assert!(shown.contains("ready. In a project"), "{shown}");
    }
    let (code, shown) = doctor(&["--provider", &server(CHATS), "--model", "small"]);
    assert_eq!(code, Some(3), "{shown}");
    assert!(
        shown.contains("answered without calling the tool"),
        "{shown}"
    );
}

#[test]
fn the_doctor_lists_the_models_when_none_was_chosen() {
    let (code, shown) = doctor(&["--provider", &server(CALLS)]);
    assert_eq!(code, Some(3), "{shown}");
    assert!(shown.contains("the server has small"), "{shown}");
    assert!(shown.contains("name one with --model"), "{shown}");
}

#[test]
fn the_demonstration_needs_nothing_but_the_binary() {
    let root = Temp::new("demo");
    let mut command = aporia();
    command
        .current_dir(root.path())
        .args(["demo", "--batch"])
        .args(
            isolation_flags()
                .into_iter()
                .filter(|flag| flag == "--allow-degraded-sandbox"),
        );
    let out = command.output().expect("demo");
    let shown = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    if err.contains("no interpreter it can use") {
        assert_eq!(out.status.code(), Some(3), "{err}");
        eprintln!("skipped: {err}");
        return;
    }
    assert_eq!(out.status.code(), Some(1), "{shown}\n{err}");
    assert!(
        shown.contains("no model is running, its replies are a script"),
        "{shown}"
    );
    assert!(shown.contains("investigation completed"), "{shown}");
    assert!(
        !shown.contains("none of the evidence"),
        "the script quotes a number it did not measure: {shown}"
    );

    // What the session suggests at its end works as printed, with nothing to fill in.
    for (arguments, expected) in [
        (vec!["agent", "report", "latest"], "outcome completed"),
        (vec!["agent", "diff"], "+++ b/"),
        (vec!["agent", "list"], "completed"),
    ] {
        let out = aporia()
            .current_dir(root.path())
            .args(&arguments)
            .output()
            .expect("follow-up");
        let shown = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(out.status.code(), Some(0), "{arguments:?}: {shown}");
        assert!(shown.contains(expected), "{arguments:?}: {shown}");
    }
    assert_eq!(
        std::fs::read_to_string(root.path().join(".aporia/.gitignore")).expect("gitignore"),
        "*\n"
    );
}

#[test]
fn the_export_a_session_suggests_works_from_inside_the_project() {
    let root = Temp::new("inside");
    let project = root.path().join("project");
    std::fs::create_dir_all(&project).expect("project");
    std::fs::write(project.join("notes.txt"), "old\n").expect("notes");
    let call = |id: &str, name: &str, arguments: &str| {
        format!(
            r#"{{"content":null,"tool_calls":[{{"id":"{id}","name":"{name}","arguments":{arguments}}}]}}"#
        )
    };
    let transcript = format!(
        r#"{{"note":"an edit","responses":[{},{},{},{},{}]}}"#,
        call("c1", "read_file", r#"{"path":"notes.txt"}"#),
        call(
            "c2",
            "propose_plan",
            r#"{"objective":"x","gaps":[{"id":"G1","title":"x","priority":"critical","why":"x","condition":"x","evidence":["F1"]}],"tasks":[{"id":"T1","title":"x","question":"x","gap_ids":["G1"],"depends_on":[],"method":"x","expected_evidence":"x","success_criteria":"x","estimated_cost":"x","risk":"x"}],"scope":{"allow_exec":[],"allow_write":true,"max_turns":16,"max_tool_calls":32,"timeout_ms":120000},"success_criteria":"x"}"#
        ),
        call(
            "c3",
            "write_file",
            r#"{"path":"notes.txt","content":"new\n"}"#
        ),
        call(
            "c4",
            "finish",
            r#"{"summary":"changed the notes","next_steps":[],"unresolved":["nothing was run"]}"#
        ),
        // The first close is refused: nothing was run after the change.
        call(
            "c5",
            "finish",
            r#"{"summary":"changed the notes","next_steps":[],"unresolved":["nothing was run"]}"#
        ),
    );
    std::fs::write(root.path().join("t.json"), transcript).expect("transcript");
    let out = aporia()
        .current_dir(&project)
        .args(["agent", ".", "--objective", "x", "--allow-write", "--batch"])
        .args(["--provider", "scripted:../t.json", "--max-turns", "16"])
        .output()
        .expect("agent");
    let shown = String::from_utf8_lossy(&out.stdout).into_owned();
    let suggested = shown
        .lines()
        .find_map(|line| line.strip_prefix("  aporia agent export "))
        .unwrap_or_else(|| panic!("no export was suggested: {shown}"));
    let out = aporia()
        .current_dir(&project)
        .args(["agent", "export"])
        .args(suggested.split_whitespace())
        .arg("--yes")
        .output()
        .expect("export");
    assert_eq!(
        out.status.code(),
        Some(0),
        "`{suggested}`: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
