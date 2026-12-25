//! After a change the host runs a command on the original files too and says what differs (#162), through the
//! real binary and in the real box.
#![cfg(any(target_os = "linux", target_os = "macos"))]

mod common;
use common::Temp;
mod scripted;
use scripted::{Ended, investigate, investigate_with};

/// The defect of the field trial's `humanize-duration` case: 1.13 is cut to 1.12.
const SECONDS: &str =
    "import math\n\ndef seconds(ms):\n    return math.floor(ms / 1000 * 100) / 100\n";
const SHOW: &str = "import sys\nfrom seconds import seconds\nfor ms in sys.argv[1:]:\n    print(seconds(int(ms)), 'seconds')\n";

fn python() -> Option<&'static str> {
    let found = ["python3", "python"].into_iter().find(|name| {
        std::process::Command::new(name)
            .arg("--version")
            .output()
            .is_ok_and(|ran| ran.status.success())
    });
    if found.is_none() {
        eprintln!("skipped: this machine has no python interpreter");
    }
    found
}

fn project(temp: &Temp) -> std::path::PathBuf {
    let project = temp.path().join("project");
    std::fs::create_dir_all(&project).expect("directory");
    std::fs::write(project.join("seconds.py"), SECONDS).expect("file");
    std::fs::write(project.join("show.py"), SHOW).expect("file");
    project
}

fn edit(old: &str, new: &str) -> (&'static str, String) {
    (
        "edit_file",
        format!(r#"{{"path":"seconds.py","old_text":"{old}","new_text":"{new}"}}"#),
    )
}

fn run(words: &[&str]) -> (&'static str, String) {
    let words: Vec<String> = words.iter().map(|word| format!("\"{word}\"")).collect();
    (
        "run_command",
        format!(r#"{{"argv":[{}]}}"#, words.join(",")),
    )
}

fn write(path: &str, content: &str) -> (&'static str, String) {
    (
        "write_file",
        format!(r#"{{"path":"{path}","content":"{content}"}}"#),
    )
}

fn runs(ended: &Ended) -> Vec<&str> {
    ended.read("run_command")
}

#[test]
fn a_value_that_the_change_altered_is_shown_beside_the_one_it_was() {
    let Some(python) = python() else { return };
    let temp = Temp::new("altered");
    let project = project(&temp);
    let ended = investigate(
        &project,
        &[python],
        &[
            run(&[python, "show.py", "1130"]),
            edit("math.floor(ms / 1000 * 100)", "round(ms / 1000 * 100)"),
            run(&[python, "show.py", "1130", "1099", "1050"]),
            run(&[python, "show.py", "2000"]),
        ],
    );
    let ran = runs(&ended);
    assert_eq!(ran.len(), 3, "{:?}", ended.results);
    // Nothing had been changed yet, so there is nothing to say.
    assert!(!ran[0].contains("original files"), "{}", ran[0]);
    assert!(
        ran[1].contains("- 1.12 seconds\n- 1.09 seconds\n+ 1.13 seconds\n+ 1.1 seconds\nstdout:\n"),
        "{}",
        ran[1]
    );
    assert!(
        ran[2].contains("does not show an effect of your change"),
        "{}",
        ran[2]
    );
    // The person reads it where the change is judged.
    assert!(
        ended
            .report
            .contains("(with the original files: other output)")
            && ended.report.contains("(with the original files: the same)"),
        "{}",
        ended.report
    );
    // And what it altered, line by line: "other output" does not say that 1.09 became 1.1 (#167).
    assert!(
        ended
            .report
            .contains("    - 1.09 seconds\n    + 1.13 seconds\n    + 1.1 seconds\n"),
        "{}",
        ended.report
    );
    assert_eq!(
        std::fs::read_to_string(project.join("seconds.py")).expect("file"),
        SECONDS
    );
    assert!(
        !ended.kept_original_copy,
        "the record kept a second copy of the project"
    );
}

#[test]
fn a_test_that_only_the_change_makes_pass_is_known_as_one() {
    let Some(python) = python() else { return };
    let temp = Temp::new("red-green");
    let project = project(&temp);
    let test = "from seconds import seconds\\nprint('checked')\\nassert seconds(1130) == 1.13, seconds(1130)\\n";
    let ended = investigate(
        &project,
        &[python],
        &[
            edit("math.floor(ms / 1000 * 100)", "round(ms / 1000 * 100)"),
            write("test_seconds.py", test),
            run(&[python, "test_seconds.py"]),
            // And one that the change breaks.
            edit("def seconds(ms):", "def second(ms):"),
            run(&[python, "show.py", "1130"]),
        ],
    );
    let ran = runs(&ended);
    assert!(
        ran[0].contains("with the original files: this command exited 1: AssertionError: 1.12"),
        "{}",
        ran[0]
    );
    assert!(ran[1].contains("ImportError"), "{}", ran[1]);
    assert!(
        ran[1].ends_with("[with the original files: this command exited 0]"),
        "{}",
        ran[1]
    );
    assert!(
        ended.report.contains("exited 0): ImportError"),
        "{}",
        ended.report
    );
}

#[test]
fn output_that_is_never_the_same_is_not_taken_for_an_effect() {
    let Some(python) = python() else { return };
    let temp = Temp::new("varies");
    let project = project(&temp);
    let noisy = "import time\\nfrom seconds import seconds\\nprint('at', time.time_ns(), 'done')\\nprint(seconds(1130))\\n";
    let wild = "import os\\nprint(os.urandom(8).hex())\\n";
    let ended = investigate(
        &project,
        &[python],
        &[
            edit("math.floor(ms / 1000 * 100)", "round(ms / 1000 * 100)"),
            write("noisy.py", noisy),
            write("wild.py", wild),
            run(&[python, "noisy.py"]),
            run(&[python, "wild.py"]),
        ],
    );
    let ran = runs(&ended);
    assert!(
        ran[0].contains("want every difference\n- 1.12\n+ 1.13\nstdout:"),
        "{}",
        ran[0]
    );
    assert!(!ran[1].contains("original files"), "{}", ran[1]);
}

#[test]
fn what_the_changed_files_built_is_never_taken_for_the_original() {
    let Some(python) = python() else { return };
    let temp = Temp::new("built");
    let project = project(&temp);
    // Its product is written once and then left alone, as `make` does.
    let build = "import os\\nfrom seconds import seconds\\nif not os.path.exists('out.txt'):\\n    open('out.txt', 'w').write(str(seconds(1130)))\\n";
    let ended = investigate(
        &project,
        &[python],
        &[
            write("build.py", build),
            edit("math.floor(ms / 1000 * 100)", "round(ms / 1000 * 100)"),
            run(&[python, "build.py"]),
            run(&[python, "-c", "print(open('out.txt').read())"]),
        ],
    );
    let ran = runs(&ended);
    assert!(ran[1].contains("- 1.12\n+ 1.13\n"), "{}", ran[1]);
}

#[test]
fn it_can_be_left_out() {
    let Some(python) = python() else { return };
    let temp = Temp::new("off");
    let project = project(&temp);
    let calls = [
        edit("math.floor(ms / 1000 * 100)", "round(ms / 1000 * 100)"),
        run(&[python, "show.py", "1130"]),
    ];
    let ended = investigate_with(&project, &[python], &calls, &["--no-comparison"]);
    assert!(runs(&ended)[0].contains("1.13 seconds"));
    assert!(!ended.journal.contains("with the original files"));
    assert!(ended.journal.contains("\"compare_with_original\":false"));
}

/// Rust runs tests on several threads and prints them as they end, so `cargo test` was never compared (#169).
#[test]
fn lines_that_come_in_another_order_each_time_are_compared_without_it() {
    let Some(python) = python() else { return };
    let temp = Temp::new("shuffled");
    let project = project(&temp);
    // The file named as the first argument has the lines; the second says what is between them and the verdict.
    let shuffle = "import random, sys\nfrom seconds import seconds\nlines = [f'{sys.argv[1]}{n}{sys.argv[2]}{seconds(n)}' for n in range(1000, 1100, 5)]\nrandom.SystemRandom().shuffle(lines)\nprint('running 20 tests')\nprint('\\n'.join(lines))\nprint('done')\n";
    std::fs::write(project.join("shuffle.py"), shuffle).expect("file");
    std::fs::write(
        project.join("order.py"),
        "from seconds import seconds\nprint('\\n'.join(sorted('ba', key=lambda c: seconds(1130) * ord(c) * (1 if seconds(1130) > 1.125 else -1))))\n",
    )
    .expect("file");
    let ended = investigate(
        &project,
        &[python],
        &[
            edit("import math", "import math  # no effect"),
            run(&[python, "shuffle.py", "reading ", " is "]),
            run(&[python, "shuffle.py", "test at_", " ... ok "]),
            edit("math.floor(ms / 1000 * 100)", "round(ms / 1000 * 100)"),
            run(&[python, "shuffle.py", "reading ", " is "]),
            run(&[python, "shuffle.py", "test at_", " ... ok "]),
            // An order that stays is what the program says.
            run(&[python, "order.py"]),
        ],
    );
    let runs = runs(&ended);
    for same in &runs[..2] {
        assert!(
            same.contains("with the original files: the same output"),
            "{same}"
        );
    }
    for (altered, line) in runs[2..4]
        .iter()
        .zip(["reading 1055 is ", "test at_1055 ... ok "])
    {
        assert!(altered.contains("the output differs"), "{altered}");
        assert!(altered.contains(&format!("\n+ {line}1.06")), "{altered}");
        assert!(
            !altered.contains("- reading 1000") && !altered.contains("- done"),
            "{altered}"
        );
    }
    assert!(runs[4].contains("the output differs"), "{}", runs[4]);
}
