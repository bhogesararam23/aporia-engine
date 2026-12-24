//! `aporia demo`: a complete investigation on a machine without a model.
//!
//! The model's side is a recorded transcript, and the command says so. Everything else is what any
//! investigation does: the plan waits for approval, the programs run in the private view, the file is
//! changed in a copy, and the record can be verified and exported.

use crate::doctor::{Bench, VIEW_ADVICE, shown_path, usable};
use crate::refuse::{refuse, unknown_flag};
use crate::run::Exit;
use aporia_agent::isolation::IsolationConfig;
use std::io::Write;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: aporia demo [--batch] [--step] [--allow-degraded-sandbox]
  Investigate a small project with a real defect, with a recorded model in place of a live one. The
  project is written to .aporia/demo and the record to .aporia/investigations, in this directory.
  --batch approves the plan for you; --step stops after every turn. Needs python3, python or node.
  exit: that of `aporia agent`; 1 is expected here, because the demonstration finds a critical defect
";

/// One project of `software/examples`, built into the binary.
struct Demo {
    name: &'static str,
    /// The names its interpreter may have on this machine.
    interpreters: &'static [&'static str],
    /// The interpreter the transcript names.
    recorded: &'static str,
    objective: &'static str,
    transcript: &'static str,
    files: &'static [(&'static str, &'static str)],
}

macro_rules! example {
    ($path:literal) => {
        include_str!(concat!("../../../examples/", $path))
    };
}

const DEMOS: [Demo; 2] = [
    Demo {
        name: "integration",
        interpreters: &["python3", "python"],
        recorded: "\"python\"",
        objective: "find out why the integration estimate is wrong, fix it, and check the fix",
        transcript: example!("transcripts/agent-demo.json"),
        files: &[
            ("README.md", example!("agent-demo/README.md")),
            ("baseline.json", example!("agent-demo/baseline.json")),
            ("experiment.py", example!("agent-demo/experiment.py")),
            ("params.json", example!("agent-demo/params.json")),
            ("rule.py", example!("agent-demo/rule.py")),
            (
                "tests/test_rule.py",
                example!("agent-demo/tests/test_rule.py"),
            ),
        ],
    },
    Demo {
        name: "variance",
        interpreters: &["node"],
        recorded: "\"node\"",
        objective: "find out why the variance is wrong, fix it, and check the fix",
        transcript: example!("transcripts/agent-demo-node.json"),
        files: &[
            ("README.md", example!("agent-demo-node/README.md")),
            ("baseline.json", example!("agent-demo-node/baseline.json")),
            ("experiment.js", example!("agent-demo-node/experiment.js")),
            (
                "measurements.csv",
                example!("agent-demo-node/measurements.csv"),
            ),
            ("pipeline.js", example!("agent-demo-node/pipeline.js")),
            (
                "tests/test_pipeline.js",
                example!("agent-demo-node/tests/test_pipeline.js"),
            ),
        ],
    },
];

/// The command.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    if crate::run::help_requested(flags) {
        let _ = write!(out, "{USAGE}");
        return Exit::Clean;
    }
    let mut passed: Vec<String> = Vec::new();
    for word in flags {
        if !["--batch", "--step", "--allow-degraded-sandbox"].contains(&word.as_str()) {
            let reason = if word.starts_with("--") {
                unknown_flag(word, USAGE)
            } else {
                format!("unexpected `{word}`; the demonstration brings its own project")
            };
            refuse(err, "aporia demo", &reason);
            return Exit::Usage;
        }
        passed.push(word.clone());
    }
    let degraded = passed.iter().any(|flag| flag == "--allow-degraded-sandbox");
    let (demo, interpreter) = match choose(degraded) {
        Ok(chosen) => chosen,
        Err(reasons) => {
            let _ = writeln!(
                err,
                "aporia demo: no interpreter it can use:\n  {}\n{VIEW_ADVICE}",
                reasons.join("\n  ")
            );
            return Exit::Input;
        }
    };
    let (project, transcript) = match write_project(demo, interpreter) {
        Ok(paths) => paths,
        Err(reason) => {
            let _ = writeln!(err, "aporia demo: {reason}");
            return Exit::Input;
        }
    };
    let _ = writeln!(
        out,
        "A demonstration: the model's replies are a recording, everything else happens here and now.\nThe project is {}. Approve the plan with y to go on.\n",
        shown_path(&project)
    );
    let mut arguments = vec![
        project.display().to_string(),
        "--objective".to_string(),
        demo.objective.to_string(),
        "--provider".to_string(),
        format!("scripted:{}", transcript.display()),
        "--allow-exec".to_string(),
        interpreter.to_string(),
        "--allow-write".to_string(),
    ];
    arguments.extend(passed);
    crate::agent::command(&arguments, out, err)
}

/// The first demonstration whose interpreter runs here, or why none does.
fn choose(degraded: bool) -> Result<(&'static Demo, &'static str), Vec<String>> {
    static CHOICES: [Demo; 2] = DEMOS;
    let bench = Bench::new().map_err(|reason| vec![reason])?;
    let mut reasons = Vec::new();
    for demo in &CHOICES {
        for interpreter in demo.interpreters {
            let config = if degraded {
                IsolationConfig::degraded()
            } else {
                IsolationConfig::default()
            };
            match usable(&bench, interpreter, config) {
                Ok(()) => return Ok((demo, interpreter)),
                Err(reason) => reasons.push(reason),
            }
        }
    }
    Err(reasons)
}

/// Write the project and its transcript, the same bytes every time.
fn write_project(demo: &Demo, interpreter: &str) -> Result<(PathBuf, PathBuf), String> {
    let root = Path::new(".aporia").join("demo");
    let project = root.join(demo.name);
    for (name, text) in demo.files {
        write(&project.join(name), text)?;
    }
    let transcript = root.join(format!("{}.transcript.json", demo.name));
    write(
        &transcript,
        &demo
            .transcript
            .replace(demo.recorded, &format!("\"{interpreter}\"")),
    )?;
    Ok((project, transcript))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("cannot write {}: {error}", path.display());
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    std::fs::write(path, text).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demonstrations_carry_every_file_of_their_project() {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        for (demo, directory) in DEMOS.iter().zip(["agent-demo", "agent-demo-node"]) {
            let project = examples.join(directory);
            let mut on_disk = 0;
            for folder in [project.clone(), project.join("tests")] {
                on_disk += std::fs::read_dir(folder)
                    .unwrap()
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().is_file())
                    .count();
            }
            assert_eq!(on_disk, demo.files.len(), "{directory}");
            assert!(demo.transcript.contains(demo.recorded), "{directory}");
        }
    }
}
