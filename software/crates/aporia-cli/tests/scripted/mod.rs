//! A whole investigation through the real binary, with a model whose replies are written down beforehand.
#![allow(dead_code)]

use crate::common::{Ran, Temp, aporia, isolation_flags};
use aporia_store::Json;
use std::path::Path;

/// What an investigation of a project left behind.
pub struct Ended {
    pub ran: Ran,
    /// Each completed tool call: its name and the text the model read.
    pub results: Vec<(String, String)>,
    pub report: String,
    pub journal: String,
    /// Every file of the record, one after the other, without the directories in it (the copy of the project).
    pub record: String,
    pub kept_modules: bool,
    pub kept_original_copy: bool,
}

impl Ended {
    /// The texts the model read from the calls of one tool.
    pub fn read(&self, tool: &str) -> Vec<&str> {
        self.results
            .iter()
            .filter(|(name, _)| name == tool)
            .map(|(_, text)| text.as_str())
            .collect()
    }
}

/// A scripted investigation of `project` that has `programs` approved and then makes `calls`, each a tool
/// name and its arguments as JSON.
pub fn investigate(project: &Path, programs: &[&str], calls: &[(&str, String)]) -> Ended {
    investigate_with(project, programs, calls, &[])
}

pub fn investigate_with(
    project: &Path,
    programs: &[&str],
    calls: &[(&str, String)],
    more: &[&str],
) -> Ended {
    let list = programs
        .iter()
        .map(|program| format!("\"{program}\""))
        .collect::<Vec<_>>()
        .join(",");
    let plan = format!(
        r#"{{"objective":"o","gaps":[{{"id":"G1","title":"t","priority":"critical","why":"w","condition":"c","evidence":["F1"]}}],"tasks":[{{"id":"T1","title":"t","question":"q","gap_ids":["G1"],"depends_on":[],"method":"m","expected_evidence":"e","success_criteria":"s","estimated_cost":"c","risk":"r"}}],"scope":{{"allow_exec":[{list}],"allow_write":true,"max_turns":20,"max_tool_calls":30,"timeout_ms":600000}},"success_criteria":"s"}}"#
    );
    let finish = r#"{"summary":"s","next_steps":[],"unresolved":["u"]}"#.to_string();
    let mut all = vec![("list_files", "{}".to_string()), ("propose_plan", plan)];
    all.extend(calls.iter().cloned());
    // The first close can be refused when nothing ran after a change.
    all.extend([("finish", finish.clone()), ("finish", finish)]);
    let responses: Vec<String> = all
        .iter()
        .enumerate()
        .map(|(index, (name, arguments))| {
            format!(
                r#"{{"content":null,"tool_calls":[{{"id":"c{index}","name":"{name}","arguments":{arguments}}}]}}"#
            )
        })
        .collect();
    let work = Temp::new("ordinary");
    let transcript = work.path().join("transcript.json");
    std::fs::write(
        &transcript,
        format!(r#"{{"responses":[{}]}}"#, responses.join(",")),
    )
    .expect("transcript");
    let mut flags: Vec<String> = [
        "agent",
        &project.display().to_string(),
        "--objective",
        "o",
        "--allow-write",
        "--batch",
        "--provider",
        &format!("scripted:{}", transcript.display()),
        "--workdir",
        &work.path().join("inv").display().to_string(),
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    for program in programs {
        flags.extend(["--allow-exec".to_string(), (*program).to_string()]);
    }
    flags.extend(more.iter().map(ToString::to_string));
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    let record = std::fs::read_dir(work.path().join("inv"))
        .unwrap_or_else(|_| panic!("no record: {}", ran.stderr))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    let journal = std::fs::read_to_string(record.join("journal.jsonl")).expect("journal");
    let mut results = Vec::new();
    for line in journal.lines() {
        let event = Json::parse(line).expect("an event");
        if event.get("kind").and_then(Json::as_str) != Some("tool.completed") {
            continue;
        }
        let text = |key: &str| {
            event
                .get("payload")
                .and_then(|payload| payload.get(key))
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_string()
        };
        results.push((text("name"), text("text")));
    }
    let report = std::fs::read_to_string(record.join("report.md")).unwrap_or_default();
    let files: Vec<String> = std::fs::read_dir(&record)
        .expect("the record")
        .filter_map(Result::ok)
        .filter_map(|entry| std::fs::read(entry.path()).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect();
    Ended {
        record: files.concat(),
        ran,
        results,
        report,
        journal,
        kept_modules: record.join("workspace/node_modules").exists(),
        kept_original_copy: record.join("before/workspace").exists(),
    }
}
