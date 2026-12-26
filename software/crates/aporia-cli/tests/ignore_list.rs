//! What a project's `.aporiaignore` names does not reach the model (#220), through the real binary.

use std::path::{Path, PathBuf};

mod common;
use common::Temp;
mod scripted;
use scripted::{Ended, investigate, investigate_with};

const CANARY: &str = "canary-51c0de";

fn project(temp: &Temp, list: &str) -> PathBuf {
    let project = temp.path().join("project");
    std::fs::create_dir_all(project.join("raw/deep")).expect("directories");
    std::fs::create_dir_all(project.join("notes")).expect("directories");
    for (name, text) in [
        (".aporiaignore", list),
        ("patients.csv", CANARY),
        ("raw/deep/scan.txt", CANARY),
        // The inspection sends the beginning of a README before any tool is called.
        ("notes/README.md", CANARY),
        (
            "app.py",
            "import pathlib\nprint(len(pathlib.Path('patients.csv').read_text()))\n",
        ),
    ] {
        std::fs::write(project.join(name), text).expect("file");
    }
    project
}

fn reads() -> Vec<(&'static str, String)> {
    [
        ("read_file", r#"{"path":"patients.csv"}"#),
        ("read_file", r#"{"path":"./notes/README.md"}"#),
        ("search_text", r#"{"pattern":"canary"}"#),
        ("write_file", r#"{"path":"raw/new.txt","content":"x"}"#),
        ("write_file", r#"{"path":".aporiaignore","content":""}"#),
        ("inspect_project", "{}"),
        ("inspect_configuration", "{}"),
    ]
    .map(|(name, arguments)| (name, arguments.to_string()))
    .to_vec()
}

const LIST: &str = "# who is ill\n*.CSV\nraw/\nnotes\npatiens.txt\n";

/// The whole record on the disk but the programs' own copy, and what was printed.
fn nothing_told_the_canary(ended: &Ended) {
    for (what, text) in [
        ("the screen", &ended.ran.stdout),
        ("the errors", &ended.ran.stderr),
        ("the report", &ended.report),
        ("the journal", &ended.journal),
        ("the record", &ended.record),
    ] {
        assert!(!text.contains(CANARY), "{what}: {text}");
    }
}

#[test]
fn what_the_list_names_is_left_out_everywhere_and_said() {
    let temp = Temp::new("ignore");
    let project = project(&temp, LIST);

    let ended = investigate(&project, &[], &reads());

    nothing_told_the_canary(&ended);
    for told in [&ended.ran.stdout, &ended.report] {
        for line in [
            ".aporiaignore: it says what else stays out; nothing was found for `patiens.txt` (line 5)",
            "patients.csv: the project's .aporiaignore names it",
            "raw: the project's .aporiaignore names it",
            "notes: the project's .aporiaignore names it",
        ] {
            assert!(told.contains(line), "{line}: {told}");
        }
    }
    for refused in ended
        .read("read_file")
        .iter()
        .chain(&ended.read("write_file"))
    {
        assert!(
            refused.contains("the project's .aporiaignore says that it stays out"),
            "{refused}"
        );
    }
    assert_eq!(ended.read("write_file").len(), 2);
}

#[test]
fn a_program_gets_a_file_that_the_person_asked_for_and_the_model_does_not() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    let there = std::process::Command::new(python)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if !there {
        return;
    }
    let temp = Temp::new("ignore-in");
    let project = project(&temp, LIST);
    let mut calls = reads();
    calls.push((
        "run_command",
        format!(r#"{{"argv":["{python}","app.py"]}}"#),
    ));

    let ended = investigate_with(
        &project,
        &[python],
        &calls,
        &[
            "--include-file",
            "patients.csv",
            "--include-file",
            "raw/deep/scan.txt",
        ],
    );

    nothing_told_the_canary(&ended);
    let ran = ended.read("run_command")[0];
    assert!(ran.contains(&CANARY.len().to_string()), "{ran}");
    assert!(ended.read("read_file")[0].contains("stays out"));
}

/// Tools that do not show a file as such, but what is in it: the documentation about a changed name, and JSON.
#[test]
fn what_is_in_a_file_the_person_put_there_is_not_shown_in_another_way() {
    let temp = Temp::new("ignore-around");
    let project = project(&temp, "notes/\nresult.json\n");
    let notes = format!("# Notes\n\n`day_rate` is {CANARY}, as agreed with the customer.\n");
    std::fs::write(project.join("notes/README.md"), &notes).expect("file");
    std::fs::write(project.join("rates.py"), "day_rate = 1\n").expect("file");
    let json = format!(r#"{{"private_key":"{CANARY}"}}"#);
    std::fs::write(project.join("result.json"), &json).expect("file");
    std::fs::write(project.join("account.json"), &json).expect("file");
    let calls = [
        (
            "edit_file",
            r#"{"path":"rates.py","old_text":"day_rate = 1","new_text":"day_rate = 2"}"#
                .to_string(),
        ),
        ("read_results", r#"{"path":"result.json"}"#.to_string()),
        ("read_results", r#"{"path":"account.json"}"#.to_string()),
    ];
    let include = ["notes/README.md", "result.json", "account.json"]
        .iter()
        .flat_map(|name| ["--include-file", name])
        .collect::<Vec<_>>();

    let ended = investigate_with(&project, &[], &calls, &include);

    nothing_told_the_canary(&ended);
    assert!(ended.read("edit_file")[0].contains("edited rates.py"));
    let read = ended.read("read_results");
    assert!(read[0].contains("stays out"), "{read:?}");
    assert!(read[1].contains("it is not shown"), "{read:?}");

    // The same documentation is shown where nothing names it, so the test above says something.
    std::fs::remove_file(project.join(".aporiaignore")).expect("removed");
    let open = investigate(&project, &[], &calls[..1]);
    assert!(open.read("edit_file")[0].contains(CANARY));
}

fn refused(project: &Path) -> String {
    let words = ["sandbox", &project.display().to_string(), "--", "started"].map(String::from);
    let ran = common::aporia(&words);
    assert_ne!(ran.code, Some(0), "{}", ran.stdout);
    ran.stderr
}

#[test]
fn a_list_that_is_not_understood_stops_everything() {
    let temp = Temp::new("ignore-bad");
    let project = project(&temp, "*.csv\n!patients.csv\n");

    let said = refused(&project);

    assert!(
        said.contains("line 2 of .aporiaignore, `!patients.csv`, wants to put something back"),
        "{said}"
    );
}

#[cfg(unix)]
#[test]
fn a_link_is_not_a_way_around_it() {
    let temp = Temp::new("ignore-link");
    let project = project(&temp, LIST);
    std::os::unix::fs::symlink("patients.csv", project.join("table.txt")).expect("link");
    std::os::unix::fs::symlink("raw", project.join("pictures")).expect("link");

    let ended = investigate(
        &project,
        &[],
        &[
            ("read_file", r#"{"path":"table.txt"}"#.to_string()),
            (
                "read_file",
                r#"{"path":"pictures/deep/scan.txt"}"#.to_string(),
            ),
        ],
    );

    nothing_told_the_canary(&ended);
    assert!(
        ended
            .report
            .contains("pictures: it is a link to what .aporiaignore names"),
        "{}",
        ended.report
    );
}
