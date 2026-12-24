//! What the command says when it is asked what it says.
//!
//! Part of a front door is being answerable: a person typing `--help` at a command they have never
//! used, or trying to record which build produced a number they are quoting. Before this file, no
//! test in the repository exercised `--help` on any command — and the behaviour it now pins was a
//! trap: `aporia replay --help` read `--help` as the archive directory and answered that no such
//! archive existed, with the exit status that means "the input is not usable". A question about words
//! answered as a missing file is the kind of confusion that makes a tool feel broken when it is only
//! unwelcoming.

use std::path::Path;
use std::process::Command;

fn aporia() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aporia"))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

#[test]
fn every_command_answers_a_request_for_help_and_exits_clean() {
    for command in ["run", "replay", "report", "compare", "bench", "help"] {
        for flag in ["--help", "-h"] {
            let argv = if command == "help" {
                vec![flag.to_string()]
            } else {
                vec![command.to_string(), flag.to_string()]
            };
            let out = aporia().args(&argv).output().expect("aporia runs");
            let body = text(&out.stdout);
            assert_eq!(
                out.status.code(),
                Some(0),
                "`aporia {}` should answer, not refuse: stdout {body:?} stderr {:?}",
                argv.join(" "),
                text(&out.stderr)
            );
            assert!(
                body.contains("usage: aporia") || body.contains("usage: aporia bench"),
                "`aporia {}` printed no usage: {body:?}",
                argv.join(" ")
            );
            assert!(
                out.stderr.is_empty(),
                "help went to stderr for `{}`: {:?}",
                argv.join(" "),
                text(&out.stderr)
            );
        }
    }
}

#[test]
fn a_help_flag_is_never_mistaken_for_an_archive_directory() {
    // The specific old behaviour: `replay --help` looked for a directory named `--help` and reported
    // an unusable input. A flag is not a path, and answering it must not depend on the filesystem.
    for command in ["replay", "report"] {
        let out = aporia()
            .arg(command)
            .arg("--help")
            .output()
            .expect("aporia runs");
        let body = text(&out.stdout);
        assert_eq!(
            out.status.code(),
            Some(0),
            "`aporia {command} --help` exited with {:?}",
            out.status.code()
        );
        assert!(
            !body.contains("--help") || body.contains("usage:"),
            "`aporia {command} --help` talked about the flag as a file: {body}"
        );
    }
    // And `compare`, whose arity check is where a stray argument is most easily read as a path.
    let out = aporia()
        .arg("compare")
        .arg(fixture("archive-sqrt_domain"))
        .arg("--help")
        .output()
        .expect("aporia runs");
    assert_eq!(out.status.code(), Some(0), "compare --help refused");
}

#[test]
fn a_missing_argument_still_refuses_with_status_two() {
    // Answering help must not have swallowed the refusals that were already right.
    for (argv, needle) in [
        (vec!["run"], "run needs a model file"),
        (vec!["replay"], "replay needs an archive directory"),
        (vec!["report"], "report needs an archive directory"),
        (
            vec!["compare", "one-only"],
            "compare needs exactly two archive directories",
        ),
    ] {
        let asked = argv.join(" ");
        let out = aporia().args(argv).output().expect("aporia runs");
        assert_eq!(out.status.code(), Some(2), "`aporia {asked}` -> {out:?}");
        let err = text(&out.stderr);
        assert!(err.contains(needle), "`aporia {asked}` said: {err}");
    }
}

#[test]
fn which_build_this_is_can_be_asked() {
    // The version is the workspace's own, read at compile time rather than from a dependency, and it
    // is the same value an archive records in its manifest's `tool_version` field. A reader quoting a
    // number needs to be able to say which program made it.
    let out = aporia().arg("version").output().expect("aporia runs");
    assert_eq!(out.status.code(), Some(0));
    let body = text(&out.stdout);
    assert!(body.starts_with("aporia 0."), "not a version line: {body}");
    for flag in ["--version", "-V"] {
        let same = aporia().arg(flag).output().expect("aporia runs");
        assert_eq!(same.status.code(), Some(0), "{flag} refused");
        assert_eq!(text(&same.stdout), body, "{flag} disagrees with `version`");
    }
}

#[test]
fn a_zero_timeout_is_refused_in_one_readable_sentence() {
    // This message used to contain a run of literal spaces from a line continuation that was never
    // read as prose: "0 would mean                              'never wait'". The refusal is the
    // same one; the sentence is now the one that was meant to be written.
    let out = aporia()
        .arg("run")
        .arg(fixture("clean.ap"))
        .args(["--timeout", "0"])
        .output()
        .expect("aporia runs");
    assert_eq!(out.status.code(), Some(2));
    let err = text(&out.stderr);
    assert!(
        err.contains("0 would mean 'never wait'"),
        "the refusal is not one sentence: {err}"
    );
    assert!(
        !err.contains("  "),
        "the refusal still carries the run of spaces: {err:?}"
    );
}

#[test]
fn a_zero_budget_is_refused_with_usage_status() {
    let out = aporia()
        .arg("run")
        .arg(fixture("clean.ap"))
        .args(["--budget", "0"])
        .output()
        .expect("aporia runs");
    assert_eq!(out.status.code(), Some(2));
    let err = text(&out.stderr);
    assert!(
        err.contains("--budget needs a positive number"),
        "the refusal did not explain that budget must be positive: {err}"
    );
}

#[test]
fn usage_lists_e2_in_bench_commands() {
    let out = aporia().arg("help").output().expect("aporia runs");
    assert_eq!(out.status.code(), Some(0));
    let body = text(&out.stdout);
    assert!(
        body.contains("explain, e2"),
        "the usage text does not list e2 among bench commands: {body}"
    );
}

fn argv(words: &[&str]) -> Vec<String> {
    words.iter().map(ToString::to_string).collect()
}

#[test]
fn only_the_flags_ask_for_help_anywhere_and_the_bare_word_only_on_its_own() {
    use aporia_cli::run::help_requested;
    assert!(help_requested(&argv(&["--help"])));
    assert!(help_requested(&argv(&["model.ap", "-h"])));
    assert!(help_requested(&argv(&["--budget", "10", "--help"])));
    assert!(help_requested(&argv(&["help"])));
    // A value that happens to be called `help` is a value.
    assert!(!help_requested(&argv(&["help", "--budget", "10"])));
    assert!(!help_requested(&argv(&["proj", "--objective", "help"])));
    assert!(!help_requested(&argv(&["./help"])));
    assert!(!help_requested(&argv(&[])));
}

#[test]
fn a_model_called_help_is_run_not_mistaken_for_a_request_for_usage() {
    // Before: `aporia run help --budget 10` printed the usage text and exited 0 without looking for
    // the file. Now `help` is the path, and it does not exist, which is an input error.
    let out = aporia()
        .args(["run", "help", "--budget", "10"])
        .output()
        .expect("aporia runs");
    assert_eq!(out.status.code(), Some(3), "{}", text(&out.stderr));
    assert!(!text(&out.stdout).contains("usage: aporia"));
}

#[test]
fn an_objective_called_help_does_not_print_usage_and_succeed() {
    let out = aporia()
        .args([
            "investigate",
            "no-such-project",
            "--objective",
            "help",
            "--provider",
            "scripted:none.json",
        ])
        .output()
        .expect("aporia runs");
    assert!(
        !text(&out.stdout).contains("usage: aporia"),
        "{}",
        text(&out.stdout)
    );
    assert_ne!(out.status.code(), Some(0), "{}", text(&out.stderr));
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_unicode_is_a_usage_error_not_a_panic() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    // A path with a byte that is not UTF-8 is a legal Linux file name. It used to panic inside
    // `std::env::args()` (exit 101, a status outside the documented table).
    let bad = OsStr::from_bytes(b"\xff.ap");
    for command in ["run", "replay", "report", "bench"] {
        let out = aporia()
            .arg(command)
            .arg(bad)
            .output()
            .expect("aporia runs");
        let shown = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{command}: {shown}");
        assert!(shown.contains("is not valid Unicode"), "{command}: {shown}");
        assert!(!shown.contains("panicked"), "{command}: {shown}");
    }
}

#[cfg(unix)]
#[test]
fn a_reader_that_goes_away_ends_the_command_quietly_not_with_a_panic() {
    use std::io::Read;
    use std::process::Stdio;
    // `aporia bench list | head -c 20` used to panic ("failed printing to stdout: Broken pipe") and
    // exit 101, a status outside the documented table. The reader here is closed before the child
    // has started up, so its first write finds nobody there.
    for argv in [vec!["bench", "list"], vec!["help"], vec!["bench", "audit"]] {
        let mut child = aporia()
            .args(&argv)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("aporia starts");
        drop(child.stdout.take());
        let mut stderr = String::new();
        child
            .stderr
            .take()
            .expect("stderr")
            .read_to_string(&mut stderr)
            .expect("read stderr");
        let status = child.wait().expect("wait");
        assert_eq!(
            status.code(),
            Some(0),
            "`aporia {}`: {stderr}",
            argv.join(" ")
        );
        assert!(
            !stderr.contains("panicked"),
            "`aporia {}`: {stderr}",
            argv.join(" ")
        );
    }
}

#[test]
fn the_provider_timeout_is_a_flag_with_a_range_on_every_front_end() {
    // The 120-second value used to be fixed in the source. `--provider-timeout` is how long one
    // request to the model may take in total; `--timeout` is the investigation's own budget.
    for command in ["agent", "investigate"] {
        for bad in ["0", "3600001", "soon"] {
            let out = aporia()
                .args([
                    command,
                    "no-such-project",
                    "--objective",
                    "x",
                    "--provider",
                    "scripted:none.json",
                    "--provider-timeout",
                    bad,
                ])
                .output()
                .expect("aporia runs");
            assert_eq!(
                out.status.code(),
                Some(2),
                "{command} --provider-timeout {bad}: {}",
                text(&out.stderr)
            );
            assert!(
                text(&out.stderr).contains("--provider-timeout"),
                "{command} {bad}: {}",
                text(&out.stderr)
            );
        }
        let help = aporia().args([command, "--help"]).output().expect("runs");
        assert!(
            text(&help.stdout).contains("--provider-timeout"),
            "{command} usage does not mention the flag"
        );
    }
}

#[test]
fn the_usage_text_mentions_every_flag_the_agent_actually_takes() {
    // The HTTPS provider and its flags shipped while the help text still described a plain-HTTP
    // tool. The agent's flag parser is the source of truth, so the flags are read out of it.
    let overview = text(&aporia().arg("help").output().expect("runs").stdout);
    let agent = text(
        &aporia()
            .args(["agent", "--help"])
            .output()
            .expect("runs")
            .stdout,
    );
    let mut flags: Vec<String> = Vec::new();
    for source in ["src/flags.rs", "src/agent.rs"] {
        let code = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(source))
            .expect("source");
        let parser = code.split("#[cfg(test)]").next().expect("code");
        flags.extend(
            parser
                .lines()
                .filter(|line| line.contains("=>"))
                .filter_map(|line| line.trim().strip_prefix('"'))
                .filter_map(|line| line.split('"').next())
                .filter(|word| word.starts_with("--"))
                .map(str::to_string),
        );
    }
    assert!(flags.len() > 20, "the parser was not read: {flags:?}");
    for flag in flags {
        assert!(agent.contains(&flag), "`aporia agent --help` omits {flag}");
    }
    assert!(overview.contains("aporia agent --help"), "{overview}");
    assert!(agent.contains("https://host/v1"), "{agent}");
}

#[test]
fn a_mistake_is_answered_in_two_lines() {
    for (args, hint) in [
        (vec!["agnt"], "did you mean `agent`?"),
        (
            vec!["agent", ".", "--objetive", "x"],
            "did you mean `--objective`?",
        ),
        (vec!["agent", "lst"], "did you mean `list`?"),
        (vec!["agent", "."], "say in a sentence what to find out"),
        (
            vec!["run", "model.ap", "--budgte", "4"],
            "did you mean `--budget`?",
        ),
    ] {
        let out = aporia().args(&args).output().expect("aporia runs");
        let err = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {err}");
        assert!(err.contains(hint), "{args:?}: {err}");
        assert_eq!(err.lines().count(), 2, "{args:?}: {err}");
    }
}
