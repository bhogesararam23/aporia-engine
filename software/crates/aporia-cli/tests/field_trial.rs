//! The field trial's script (`scripts/field_trial.py`): what it refuses, and what each grade means. The packages
//! here are made up and served from files, so nothing is downloaded. The real ones are checked by the
//! `field-trial` workflow.
//!
//! Only where a view is built: the script runs a check in `aporia sandbox` and has no weaker mode.
#![cfg(unix)]

mod common;
use common::{Temp, view_expected};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn software() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A program that doubles, and a check that tries it with 0 to 9.
const CHECK: &str = r#"
import json, sys
sys.path.insert(0, sys.argv[1])
from twice import twice
print(json.dumps({"cases": 10, "wrong": [str(n) for n in range(10) if twice(n) != 2 * n]}))
"#;
/// Right for 0 and 2 only.
const DEFECTIVE: &str = "def twice(n):\n    return n * n\n";
const FIXED: &str = "def twice(n):\n    return n + n\n";

struct Trial {
    temp: Temp,
}

impl Trial {
    fn new(tag: &str, defective: &str, fixed: &str) -> Self {
        let trial = Self {
            temp: Temp::new(tag),
        };
        let checks = trial.at("trial/checks");
        fs::create_dir_all(&checks).expect("checks");
        fs::write(checks.join("twice.py"), CHECK).expect("check");
        let releases = [("1.0", defective), ("1.1", fixed)].map(|(version, source)| {
            let package = trial.at(&format!("made/twice-{version}"));
            fs::create_dir_all(&package).expect("package");
            fs::write(package.join("twice.py"), source).expect("source");
            let archive = trial.at(&format!("twice-{version}.tar.gz"));
            let made = Command::new("tar")
                .arg("-czf")
                .arg(&archive)
                .arg("-C")
                .arg(trial.at("made"))
                .arg(format!("twice-{version}"))
                .status()
                .expect("tar");
            assert!(made.success());
            let digest = aporia_store::digest::sha256_hex(&fs::read(&archive).expect("archive"));
            format!(
                r#"{{"version": "{version}", "url": "file://{}", "sha256": "{digest}"}}"#,
                archive.display()
            )
        });
        let catalogue = format!(
            r#"{{"cases": [{{"id": "twice", "package": "twice", "program": "python3",
                "objective": "twice(3) returns 9 and not 6.",
                "check": ["python3", "-I", "check/twice.py", "project"],
                "defective": {}, "fixed": {}}}]}}"#,
            releases[0], releases[1]
        );
        fs::write(trial.at("trial/cases.json"), catalogue).expect("catalogue");
        trial
    }

    fn at(&self, relative: &str) -> PathBuf {
        self.temp.path().join(relative)
    }

    /// Run the script. Its standard output, or what it said when it refused.
    fn script(&self, args: &[&str]) -> Result<String, String> {
        let ran = Command::new("python3")
            .arg(software().join("scripts/field_trial.py"))
            .args(args)
            .env("APORIA", env!("CARGO_BIN_EXE_aporia"))
            .env("APORIA_FIELD_TRIAL", self.at("trial"))
            .env("CARGO_TARGET_DIR", self.at("target"))
            .output()
            .expect("python3");
        if ran.status.success() {
            Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
        } else {
            Err(String::from_utf8_lossy(&ran.stderr).into_owned())
        }
    }

    /// The grade of a workspace whose module is `source`.
    fn grade(&self, source: &str) -> String {
        let workspace = self.at("workspace");
        fs::create_dir_all(&workspace).expect("workspace");
        fs::write(workspace.join("twice.py"), source).expect("source");
        self.script(&["grade", "twice", workspace.to_str().expect("utf-8")])
            .expect("a grade")
    }
}

#[test]
fn a_grade_says_what_is_still_wrong_and_what_is_newly_wrong() {
    if !view_expected() {
        return;
    }
    let trial = Trial::new("trial-grade", DEFECTIVE, FIXED);
    let said = trial.script(&["verify"]).expect("verified");
    assert!(
        said.contains("8 of 10 inputs wrong in 1.0, none in 1.1"),
        "{said}"
    );
    for (source, wanted) in [
        (FIXED, "\"grade\": \"fixed\""),
        (DEFECTIVE, "\"grade\": \"not fixed\""),
        // Right for 3 as well, which is the input the report names.
        (
            "def twice(n):\n    return 6 if n == 3 else n * n\n",
            "\"grade\": \"partly fixed\"",
        ),
        // Every odd number put right, and 0 made wrong.
        (
            "def twice(n):\n    return n + n or 1\n",
            "\"grade\": \"broke something\"",
        ),
        ("def twice(n)\n", "\"grade\": \"does not run\""),
    ] {
        let said = trial.grade(source);
        assert!(said.contains(wanted), "{source}: {said}");
    }
}

/// A check that cannot tell the two releases apart grades nothing.
#[test]
fn a_case_is_refused_unless_its_check_tells_the_releases_apart() {
    if !view_expected() {
        return;
    }
    let blind = Trial::new("trial-blind", FIXED, FIXED);
    let refused = blind.script(&["verify"]).expect_err("no defect to see");
    assert!(
        refused.contains("does not show the defect in 1.0"),
        "{refused}"
    );
    let unfixed = Trial::new("trial-unfixed", DEFECTIVE, DEFECTIVE);
    let refused = unfixed.script(&["verify"]).expect_err("no fix to see");
    assert!(refused.contains("does not pass on 1.1"), "{refused}");
}

#[test]
fn a_package_that_is_not_the_one_in_the_catalogue_is_refused() {
    let trial = Trial::new("trial-digest", DEFECTIVE, FIXED);
    fs::copy(trial.at("twice-1.1.tar.gz"), trial.at("twice-1.0.tar.gz")).expect("swap");
    let project = trial.at("project");
    let refused = trial
        .script(&["prepare", "twice", project.to_str().expect("utf-8")])
        .expect_err("another package");
    assert!(refused.contains("and the catalogue says"), "{refused}");
    assert!(!project.exists());
}

/// What a model is told must not say where the defect is or that a release without it exists.
#[test]
fn the_catalogue_tells_a_symptom_and_pins_what_it_names() {
    let catalogue = fs::read_to_string(software().join("field-trial/cases.json")).expect("read");
    let objectives: Vec<&str> = catalogue
        .lines()
        .filter(|line| line.trim_start().starts_with("\"objective\""))
        .collect();
    assert!(objectives.len() >= 6);
    for objective in &objectives {
        assert!(objective.contains("Find out why, fix it, and check the fix."));
        for hint in ["version", "release", "upstream", "line ", "because"] {
            assert!(!objective.contains(hint), "`{hint}` in {objective}");
        }
    }
    let urls = catalogue.matches("\"url\": \"https://").count();
    assert_eq!(urls, 2 * objectives.len());
    let digests = catalogue
        .split("\"sha256\": \"")
        .skip(1)
        .filter(|rest| rest.split('"').next().is_some_and(|hex| hex.len() == 64))
        .count();
    assert_eq!(digests, urls);
}

/// The replies of a model, written down beforehand, as a provider.
fn scripted(trial: &Trial, name: &str, calls: &[(&str, &str)]) -> String {
    let replies: Vec<String> = calls
        .iter()
        .enumerate()
        .map(|(index, (tool, arguments))| {
            format!(
                r#"{{"content":null,"tool_calls":[{{"id":"{name}{index}","name":"{tool}","arguments":{arguments}}}]}}"#
            )
        })
        .collect();
    let path = trial.at(name);
    fs::write(&path, format!(r#"{{"responses":[{}]}}"#, replies.join(","))).expect("transcript");
    format!("scripted:{}", path.display())
}

/// A slow machine loses its server now and then, and that says nothing about the model.
#[test]
fn a_run_that_was_interrupted_goes_on_and_is_graded_at_its_end() {
    if !view_expected() {
        return;
    }
    let trial = Trial::new("trial-resume", DEFECTIVE, FIXED);
    let plan = r#"{"objective":"o","gaps":[{"id":"G1","title":"t","priority":"critical","why":"w","condition":"c","evidence":["F1"]}],"tasks":[{"id":"T1","title":"t","question":"q","gap_ids":["G1"],"depends_on":[],"method":"m","expected_evidence":"e","success_criteria":"s","estimated_cost":"c","risk":"r"}],"scope":{"allow_exec":["python3"],"allow_write":true,"max_turns":20,"max_tool_calls":30,"timeout_ms":600000},"success_criteria":"s"}"#;
    let first = scripted(
        &trial,
        "first",
        &[("list_files", "{}"), ("propose_plan", plan)],
    );
    let rest = scripted(
        &trial,
        "rest",
        &[
            (
                "edit_file",
                r#"{"path":"twice.py","old_text":"n * n","new_text":"n + n"}"#,
            ),
            (
                "run_command",
                r#"{"argv":["python3","-c","from twice import twice; print(twice(3))"]}"#,
            ),
            (
                "finish",
                r#"{"summary":"s","next_steps":[],"unresolved":[]}"#,
            ),
        ],
    );
    let with = |provider: &str, words: &[&str]| {
        let mut args = words.to_vec();
        args.extend(["--provider", provider]);
        trial.script(&args).expect("a grade")
    };

    let said = with(&first, &["run", "twice"]);
    assert!(said.contains("NOT FIXED"), "{said}");
    let run = fs::read_dir(trial.at("target/field-trial/runs"))
        .expect("runs")
        .next()
        .expect("a run")
        .expect("entry")
        .path();
    let said = with(&rest, &["resume", "twice", run.to_str().expect("utf-8")]);

    assert!(said.contains("\nFIXED: "), "{said}");
    let result = fs::read_to_string(run.join("result.json")).expect("a result");
    assert!(result.contains("\"resumed\": 1"), "{result}");
    assert!(result.contains("\"ended\": \"completed\""), "{result}");
    let table = trial
        .script(&["table", run.join("result.json").to_str().expect("utf-8")])
        .expect("a table");
    assert!(table.contains("1 of 1 fixed."), "{table}");
}
