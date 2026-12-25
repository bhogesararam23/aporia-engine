//! `aporia sandbox DIR -- PROGRAM`: one command in the box an investigation uses, without a model.

mod common;
use common::{Ran, Temp, aporia, isolation_flags, view_expected};
use std::fs;

const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };

/// A project with one file, and what running `code` in it came to.
fn python(project: &Temp, flags: &[&str], code: &str) -> Ran {
    let mut args = vec![
        "sandbox".to_string(),
        project.path().to_string_lossy().into_owned(),
    ];
    args.extend(isolation_flags());
    args.extend(flags.iter().map(ToString::to_string));
    args.extend(["--", PYTHON, "-c", code].map(str::to_string));
    aporia(&args)
}

fn project(tag: &str) -> Temp {
    let project = Temp::new(tag);
    fs::write(project.path().join("data.txt"), "kept\n").expect("write");
    project
}

#[test]
fn the_program_works_in_a_copy_and_its_status_is_the_answer() {
    let project = project("box-copy");
    let ran = python(
        &project,
        &[],
        "import sys; print(open('data.txt').read().strip()); open('data.txt','w').write('changed'); open('new','w').close(); print('to stderr', file=sys.stderr); sys.exit(7)",
    );
    assert_eq!(ran.code, Some(7), "{}", ran.stderr);
    assert_eq!(ran.stdout.trim(), "kept");
    assert!(ran.stderr.contains("to stderr"), "{}", ran.stderr);
    let level = if view_expected() {
        "isolation enforced"
    } else {
        "DEGRADED"
    };
    assert!(
        ran.stderr.to_lowercase().contains(&level.to_lowercase()),
        "how it was confined is said: {}",
        ran.stderr
    );
    let text = fs::read_to_string(project.path().join("data.txt")).expect("read");
    assert_eq!(text, "kept\n", "the project itself was written to");
    assert!(!project.path().join("new").exists());
}

#[test]
fn the_program_sees_what_an_investigations_program_would() {
    if !view_expected() {
        return;
    }
    let (project, elsewhere) = (project("box-view"), project("box-elsewhere"));
    let hidden = elsewhere.path().join("data.txt");
    let code = format!("print(open({:?}).read())", hidden.to_string_lossy());
    let ran = python(&project, &[], &code);
    assert_eq!(ran.code, Some(1), "{}", ran.stdout);
    assert!(!ran.stdout.contains("kept"));
    let shown = elsewhere.path().to_string_lossy().into_owned();
    let ran = python(&project, &["--expose-ro", &shown], &code);
    assert_eq!(ran.code, Some(0), "{}", ran.stderr);
    assert!(ran.stdout.contains("kept"));
}

/// The statuses `aporia` adds to the program's own, each with its reason on standard error.
#[test]
fn the_other_endings_have_a_status_and_a_reason() {
    let project = project("box-ends");
    let ran = python(
        &project,
        &["--timeout", "1500"],
        "import time; time.sleep(60)",
    );
    assert_eq!(ran.code, Some(124), "{}", ran.stderr);
    assert!(ran.stderr.contains("--timeout"), "{}", ran.stderr);

    let here = project.path().to_string_lossy().into_owned();
    for (args, reason) in [
        (vec!["--", "no-such-program"], "no-such-program"),
        (vec![PYTHON], "put `--` before the program"),
        (vec!["--"], "no program after `--`"),
        (vec!["--objective", "x", "--", PYTHON], "--objective"),
        (vec!["--timeout", "0", "--", PYTHON], "--timeout must be"),
    ] {
        let mut all = vec!["sandbox".to_string(), here.clone()];
        all.extend(isolation_flags());
        all.extend(args.iter().map(ToString::to_string));
        let ran = aporia(&all);
        assert_eq!(ran.code, Some(125), "{args:?}: {}", ran.stderr);
        assert!(ran.stderr.contains(reason), "{args:?}: {}", ran.stderr);
    }
}

#[cfg(unix)]
#[test]
fn a_program_that_a_signal_ended_is_not_a_success() {
    let project = project("box-signal");
    let ran = python(
        &project,
        &[],
        "import os, signal; os.kill(os.getpid(), signal.SIGTERM); print('went on')",
    );
    assert_eq!(ran.code, Some(128 + 15), "{}", ran.stderr);
    assert_eq!(ran.stdout, "");
    assert!(ran.stderr.contains("SIGTERM"), "{}", ran.stderr);
}
