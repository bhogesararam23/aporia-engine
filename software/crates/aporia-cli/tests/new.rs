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
    let line = |word: &str| text.lines().find(|l| l.starts_with(word)).expect(&text);
    let why = line("why ");
    assert!(
        why.contains("it is false for example at speed = 8"),
        "{why}"
    );
    let next = line("next ");
    assert!(
        next.contains("For speed in [10, 68] it is proven"),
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
        text.contains("times as wide as its values")
            && text.contains("look closer with `--boxes 500`"),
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

/// `use` reads files beside the model and never outside of its folder, and the archive has all of it (#276).
#[test]
fn what_a_model_uses_goes_with_it() {
    let dir = folder("use");
    std::fs::create_dir(dir.join("parts")).unwrap();
    let beam = "model beam \"\" {\n input w : mm in [1, 2]\n let area = w^2\n}\n";
    std::fs::write(dir.join("parts/beam.ap"), beam).unwrap();
    std::fs::write(dir.join("secret.ap"), beam).unwrap();
    let floor = |line: &str| {
        let text = format!(
            "model floor \"\" {{\n use {line}\n input x : mm in [1, 2]\n let y = beam.area(x)\n require y <= 4 mm^2\n}}\n"
        );
        std::fs::write(dir.join("parts/floor.ap"), &text).unwrap();
        std::fs::write(dir.join("floor.ap"), text).unwrap();
    };
    floor("\"parts/beam.ap\"");
    let (status, text) = aporia(
        &dir,
        &[
            "prove",
            "floor.ap",
            "--reading",
            "real",
            "--certificate",
            "floor.json",
        ],
    );
    assert_eq!(status, Some(0), "{text}");
    assert!(text.contains("uses   beam (parts/beam.ap)"), "{text}");
    let (status, text) = aporia(&dir, &["run", "floor.ap", "--archive", "kept"]);
    assert_eq!(status, Some(0), "{text}");
    // The file changes later, or is gone. What was archived does not change with it.
    std::fs::write(dir.join("parts/beam.ap"), beam.replace("w^2", "2 * w^2")).unwrap();
    assert_eq!(aporia(&dir, &["prove", "floor.ap"]).0, Some(1));
    std::fs::remove_file(dir.join("parts/beam.ap")).unwrap();
    let (status, text) = aporia(&dir, &["replay", "kept"]);
    assert_eq!(status, Some(0), "{text}");
    let certificate = std::fs::read_to_string(dir.join("floor.json")).unwrap();
    assert!(certificate.contains("# beam is from parts/beam.ap"));

    for (line, message) in [
        ("\"parts/beam.ap\"", "cannot read"),
        ("\"../secret.ap\"", "below the folder of the model"),
        ("\"/etc/passwd\"", "below the folder of the model"),
        ("\"secret.ap\"", "one that is used has the name of its file"),
        ("beam", "there is no model `beam` to use"),
    ] {
        floor(line);
        let (status, text) = aporia(&dir, &["prove", "floor.ap"]);
        assert_eq!(status, Some(3), "{line}: {text}");
        assert!(text.contains(message), "{line}: {text}");
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.join("secret.ap"), dir.join("parts/beam.ap")).unwrap();
        floor("\"beam.ap\"");
        let (status, text) = aporia(&dir, &["prove", "parts/floor.ap"]);
        assert_eq!(status, Some(3), "{text}");
        assert!(text.contains("leads out of the folder"), "{text}");
    }
}
