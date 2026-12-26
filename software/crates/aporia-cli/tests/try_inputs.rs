//! What a change does to inputs nobody thought of (#171, #222), through the real binary and the real box.

use std::path::{Path, PathBuf};

mod common;
use common::Temp;
mod scripted;
use scripted::{Ended, investigate};

/// The function of a field-trial kind of repair: sorting was wanted, and the duplicates came back with it.
const BEFORE: &str = "def unique(items):\n    out = []\n    for item in items:\n        if item not in out:\n            out.append(item)\n    return out\n";

fn python() -> Option<&'static str> {
    if !common::view_expected() {
        eprintln!("skipped: this machine builds no enforced view");
        return None;
    }
    let found = ["python3", "python"].into_iter().find(|name| {
        std::process::Command::new(name)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    });
    if found.is_none() {
        eprintln!("skipped: this machine has no python interpreter");
    }
    found
}

fn project(temp: &Temp, source: &str) -> PathBuf {
    let project = temp.path().join("project");
    std::fs::create_dir_all(project.join("tools")).expect("directory");
    std::fs::write(project.join("tools/__init__.py"), "").expect("file");
    std::fs::write(project.join("tools/lists.py"), source).expect("file");
    project
}

fn edit(old: &str, new: &str) -> (&'static str, String) {
    (
        "edit_file",
        format!(r#"{{"path":"tools/lists.py","old_text":"{old}","new_text":"{new}"}}"#),
    )
}

fn tried(function: &str, example: &str) -> (&'static str, String) {
    (
        "try_inputs",
        format!(r#"{{"file":"tools/lists.py","function":"{function}","examples":["{example}"]}}"#),
    )
}

fn check(python: &str) -> (&'static str, String) {
    (
        "run_command",
        format!(r#"{{"argv":["{python}","-c","import tools.lists"]}}"#),
    )
}

fn changed(python: &str, project: &Path, new: &str) -> Ended {
    investigate(
        project,
        &[python],
        &[
            edit("    return out", new),
            check(python),
            tried("unique", "[5, 3, 5, 'a']"),
        ],
    )
}

#[test]
fn a_repair_that_breaks_other_results_is_shown_to_the_model_and_to_the_person() {
    let Some(python) = python() else { return };
    let temp = Temp::new("inputs");
    let project = project(&temp, BEFORE);

    let ended = changed(python, &project, "    return items");

    let said = ended.read("try_inputs")[0];
    assert!(
        said.contains("`unique` in `tools/lists.py`: ")
            && said.contains(" give another result than with the original files, in "),
        "{said}"
    );
    assert!(
        said.contains(" times a longer result, for example unique(["),
        "{said}"
    );
    // On the screen and in the report, not only in the conversation.
    for told in [&ended.ran.stdout, &ended.report] {
        assert!(told.contains("hat else the change alters"), "{told}");
        assert!(told.contains("times a longer result"), "{told}");
    }
}

#[test]
fn a_change_that_alters_nothing_says_what_that_is_worth() {
    let Some(python) = python() else { return };
    let temp = Temp::new("inputs-same");
    let project = project(&temp, BEFORE);

    let ended = changed(python, &project, "    return list(out)");

    let said = ended.read("try_inputs")[0];
    assert!(
        said.contains(": none of 1000 inputs made from one example"),
        "{said}"
    );
    assert!(
        said.contains("fewer than 0.3% of inputs like these"),
        "{said}"
    );
}

#[test]
fn a_function_that_writes_cannot_touch_the_workspace() {
    let Some(python) = python() else { return };
    let temp = Temp::new("inputs-write");
    let source = "import pathlib\n\n\ndef keep(name):\n    pathlib.Path('kept-' + name).write_text(name)\n    return 1\n";
    let project = project(&temp, source);

    let ended = investigate(
        &project,
        &[python],
        &[
            edit("    return 1", "    return 2"),
            tried("keep", "'abc'"),
            ("list_files", "{}".to_string()),
        ],
    );

    let listed = ended.read("list_files");
    assert!(!listed[1].contains("kept-"), "{}", listed[1]);
    // It ran, and both versions failed alike. A tool that never started would leave no file either.
    let said = ended.read("try_inputs")[0];
    assert!(said.contains("none of"), "{said}");
}

#[test]
fn what_cannot_be_tried_is_said_with_the_way_out() {
    let Some(python) = python() else { return };
    let temp = Temp::new("inputs-refused");
    let project = project(&temp, BEFORE);

    let ended = investigate(
        &project,
        &[python],
        &[
            tried("unique", "[5, 3, 5]"),
            edit("    return out", "    return items"),
            tried("missing", "[5, 3, 5]"),
            tried("unique", "[]"),
            tried("unique", "open('x')"),
        ],
    );

    let said = ended.read("try_inputs");
    for (at, words) in [
        "nothing to compare with",
        "has no such function",
        "something in it to vary",
        "made of literals",
    ]
    .into_iter()
    .enumerate()
    {
        assert!(said[at].contains(words), "{at}: {}", said[at]);
    }
    // Nobody looked at other inputs in the end, and the report does not hide that.
    assert!(ended.report.contains("Nobody tried."), "{}", ended.report);
}
