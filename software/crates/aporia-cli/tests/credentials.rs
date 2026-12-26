//! A project's credentials do not reach the model (#179), through the real binary.

use std::path::{Path, PathBuf};

mod common;
use common::Temp;
mod scripted;
use scripted::{Ended, investigate, investigate_with};

const CANARY: &str = "canary-7f3a91";

fn project(temp: &Temp) -> PathBuf {
    let project = temp.path().join("project");
    std::fs::create_dir_all(project.join("config")).expect("directories");
    for (name, text) in [
        (".env", format!("API_KEY={CANARY}\n")),
        ("config/prod.env", format!("API_KEY={CANARY}\n")),
        (".env.example", "API_KEY=\n".to_string()),
        (
            "server.pem",
            format!("-----BEGIN {} KEY-----\n{CANARY}\n", "PRIVATE"),
        ),
        (
            "app.py",
            "import pathlib\nname, _, value = pathlib.Path('.env').read_text().strip().partition('=')\n\
             print(name, len(value))\n"
                .to_string(),
        ),
    ] {
        std::fs::write(project.join(name), text).expect("file");
    }
    project
}

fn reads() -> Vec<(&'static str, String)> {
    vec![
        ("read_file", r#"{"path":".env"}"#.to_string()),
        (
            "read_file_range",
            r#"{"path":"config/prod.env","start_line":1,"end_line":2}"#.to_string(),
        ),
        ("search_text", r#"{"pattern":"API_KEY"}"#.to_string()),
        (
            "write_file",
            r#"{"path":".env","content":"API_KEY=x\n"}"#.to_string(),
        ),
        ("read_file", r#"{"path":".env.example"}"#.to_string()),
    ]
}

/// What the session wrote, said and sent. A scripted model gets the text of the journal.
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
fn files_that_hold_credentials_are_left_out_and_named() {
    let temp = Temp::new("credentials");
    let project = project(&temp);

    let ended = investigate(&project, &[], &reads());

    nothing_told_the_canary(&ended);
    let listed = ended.read("list_files")[0];
    assert!(listed.contains(".env.example"), "{listed}");
    assert!(!listed.contains("server.pem"), "{listed}");
    for told in [&ended.ran.stdout, &ended.report, &ended.journal] {
        for name in [
            ".env: it holds",
            "config/prod.env: it holds",
            "server.pem: it holds a private key",
        ] {
            assert!(told.contains(name), "{name}: {told}");
        }
    }
    let read = ended.read("read_file");
    assert!(read[0].contains("is not shown"), "{read:?}");
    assert!(read[1].contains("API_KEY="), "{read:?}");
    assert!(ended.read("read_file_range")[0].contains("is not shown"));
    assert!(ended.read("write_file")[0].contains("not changed"));
    let found = ended.read("search_text")[0];
    assert!(found.contains(".env.example"), "{found}");
    assert!(!found.contains("prod.env"), "{found}");
    assert_eq!(
        std::fs::read_to_string(project.join(".env")).expect("file"),
        format!("API_KEY={CANARY}\n")
    );
}

#[test]
fn a_program_gets_the_file_the_person_asked_for_and_the_model_does_not() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    if std::process::Command::new(python)
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let temp = Temp::new("credentials-in");
    let project = project(&temp);
    let mut calls = reads();
    calls.push((
        "run_command",
        format!(r#"{{"argv":["{python}","app.py"]}}"#),
    ));

    let without = investigate(&project, &[python], &calls);
    let with = investigate_with(&project, &[python], &calls, &["--include-file", "./.env"]);

    nothing_told_the_canary(&without);
    nothing_told_the_canary(&with);
    let size = format!("API_KEY {}", CANARY.len());
    assert!(!without.read("run_command")[0].contains(&size));
    let ran = with.read("run_command")[0];
    assert!(ran.contains(&size), "{ran}");
    assert!(with.read("read_file")[0].contains("is not shown"));
    let found = with.read("search_text")[0];
    assert!(!found.contains("\n.env:"), "{found}");
    assert!(
        with.ran
            .stdout
            .contains("because the person asked for it: `./.env`"),
        "{}",
        with.ran.stdout
    );
    assert!(with.report.contains("config/prod.env: it holds"));
}

#[cfg(unix)]
#[test]
fn a_link_is_not_a_way_around_it() {
    let temp = Temp::new("credentials-link");
    let project = project(&temp);
    std::os::unix::fs::symlink(".env", project.join("settings.txt")).expect("link");

    let ended = investigate(
        &project,
        &[],
        &[("read_file", r#"{"path":"settings.txt"}"#.to_string())],
    );

    nothing_told_the_canary(&ended);
    assert!(
        ended
            .report
            .contains("settings.txt: it is a link to a file that holds"),
        "{}",
        ended.report
    );
}

#[test]
fn a_file_to_include_that_is_not_there_is_an_error() {
    let temp = Temp::new("credentials-none");
    let project = project(&temp);
    let ran = common::aporia(&[
        "agent".to_string(),
        project.display().to_string(),
        "--objective".to_string(),
        "o".to_string(),
        "--batch".to_string(),
        "--provider".to_string(),
        format!("scripted:{}", transcript(temp.path()).display()),
        "--workdir".to_string(),
        temp.path().join("inv").display().to_string(),
        "--include-file".to_string(),
        "nothing.env".to_string(),
    ]);
    assert_eq!(ran.code, Some(3), "{}", ran.stderr);
    assert!(
        ran.stderr.contains("`nothing.env` is to be included"),
        "{}",
        ran.stderr
    );
}

fn transcript(directory: &Path) -> PathBuf {
    let path = directory.join("transcript.json");
    std::fs::write(&path, r#"{"responses":[]}"#).expect("transcript");
    path
}

#[test]
fn the_sandbox_command_says_what_it_left_out_and_takes_the_same_flag() {
    let python = if cfg!(windows) { "python" } else { "python3" };
    if std::process::Command::new(python)
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let temp = Temp::new("credentials-sandbox");
    let project = project(&temp);
    let run = |more: &[&str]| {
        let mut words = vec!["sandbox".to_string(), project.display().to_string()];
        words.extend(more.iter().map(ToString::to_string));
        words.extend(common::isolation_flags());
        words.extend(["--", python, "app.py"].map(ToString::to_string));
        common::aporia(&words)
    };

    let without = run(&[]);
    assert!(
        without.stderr.contains("not in the copy: .env: it holds"),
        "{}",
        without.stderr
    );
    assert_ne!(without.code, Some(0));

    let with = run(&["--include-file", ".env"]);
    assert!(
        with.stdout.contains(&format!("API_KEY {}", CANARY.len())),
        "{}",
        with.stderr
    );
    assert!(!with.stderr.contains("copy: .env:"), "{}", with.stderr);
}
