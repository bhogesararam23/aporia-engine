//! `aporia new`: the first model anybody has, and what the program says next (#278).

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("new")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn aporia(dir: &Path, args: &[&str]) -> (Option<i32>, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_aporia"));
    let out = command.current_dir(dir).args(args).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    (out.status.code(), text.into_owned())
}

#[test]
fn the_first_model_is_proven_and_the_change_it_invites_breaks_it() {
    let dir = folder("first");
    let (status, text) = aporia(&dir, &["new", "my-first"]);
    assert_eq!(status, Some(0), "{text}");
    assert!(text.contains("aporia prove my-first.ap"), "{text}");
    let (status, text) = aporia(&dir, &["prove", "my-first.ap"]);
    assert_eq!(status, Some(0), "{text}");
    assert!(
        !text.contains("next "),
        "there is nothing left to do: {text}"
    );
    let (status, text) = aporia(&dir, &["examine", "my-first.ap"]);
    assert_eq!(status, Some(0), "{text}");

    let path = dir.join("my-first.ap");
    let model = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, model.replace("[10, 60]", "[10, 90]")).unwrap();
    let (status, text) = aporia(&dir, &["prove", "my-first.ap"]);
    assert_eq!(status, Some(1), "{text}");
    let next = text.lines().find(|l| l.starts_with("next ")).expect(&text);
    assert!(
        next.contains("it is false for example at speed = 8"),
        "{next}"
    );
}

#[test]
fn a_file_that_is_there_stays_as_it_is() {
    let dir = folder("twice");
    std::fs::write(dir.join("a.ap"), "mine").unwrap();
    let (status, text) = aporia(&dir, &["new", "a"]);
    assert_eq!(status, Some(3), "{text}");
    assert_eq!(std::fs::read_to_string(dir.join("a.ap")).unwrap(), "mine");
    for wrong in [
        &["new"][..],
        &["new", "--force"],
        &["new", "1st"],
        &["new", "a", "b"],
    ] {
        assert_eq!(aporia(&dir, wrong).0, Some(2), "{wrong:?}");
    }
}

#[test]
fn undecided_is_told_apart_from_false() {
    let dir = folder("open");
    let text = "model m \"\" {\n input x in [0, 3]\n input y in [0, 3]\n let a = sin(x * y) - sin(y * x + 1e-13)\n require a <= 1e-9\n}\n";
    std::fs::write(dir.join("m.ap"), text).unwrap();
    let (status, text) = aporia(
        &dir,
        &["prove", "m.ap", "--reading", "real", "--boxes", "50"],
    );
    assert_eq!(status, Some(9), "{text}");
    assert!(
        text.contains("undecided is not false. `--boxes 500` looks closer"),
        "{text}"
    );
}

#[test]
fn check_compiles_and_does_nothing_else() {
    let dir = folder("check");
    assert_eq!(aporia(&dir, &["new", "good"]).0, Some(0));
    let (status, text) = aporia(&dir, &["check", "good.ap"]);
    assert_eq!(status, Some(0), "{text}");
    assert!(
        text.contains("good.ap compiles: 2 inputs, 1 rule"),
        "{text}"
    );
    // A rule that is false compiles all the same.
    std::fs::write(
        dir.join("false.ap"),
        "model m \"\" {\n input x in [1, 2]\n require x <= 0\n}\n",
    )
    .unwrap();
    assert_eq!(aporia(&dir, &["check", "false.ap"]).0, Some(0));

    std::fs::write(
        dir.join("bars.ap"),
        "model m \"\" {\n input x in [1, 2]\n let y = |x|\n require y <= 3\n}\n",
    )
    .unwrap();
    let (status, text) = aporia(&dir, &["check", "bars.ap", "good.ap"]);
    assert_eq!(status, Some(3), "{text}");
    assert_eq!(
        text.matches("error:").count(),
        1,
        "one mistake, one message: {text}"
    );
    assert!(
        text.contains("good.ap compiles"),
        "the others are looked at too: {text}"
    );
    for wrong in [&["check"][..], &["check", "--fast"]] {
        assert_eq!(aporia(&dir, wrong).0, Some(2), "{wrong:?}");
    }
}
