//! Which files are tests, and which commands run them.
//!
//! The question [`crate::check`] asks is narrow: a test was changed; did anything since *execute* it? There is
//! no end to the ways a test is started (`uv run --frozen pytest`, `make test`, `manage.py test`), so this does
//! not parse them. It looks through the words of a command for the test's own name or for a runner, and
//! rules out what is known not to execute anything: a program that reads or checks files, a compile-only
//! flag, a runner pointed at other tests. A runner is taken at its word about what it discovers.

/// Programs, modules and script names that run tests.
const RUNNERS: [&str; 14] = [
    "pytest", "py.test", "unittest", "nose2", "tox", "nox", "jest", "vitest", "mocha", "ava",
    "ctest", "rspec", "phpunit", "nextest",
];

/// Programs that are given a test's name without running it.
const READERS: [&str; 34] = [
    "cat", "head", "tail", "less", "more", "grep", "rg", "wc", "ls", "stat", "file", "find", "sed",
    "awk", "diff", "git", "cp", "mv", "rm", "touch", "chmod", "echo", "printf", "black", "ruff",
    "flake8", "mypy", "pylint", "eslint", "prettier", "tsc", "rustc", "rustfmt", "test",
];

/// Words that say a command does not execute what it names.
const NOT_EXECUTED: [&str; 10] = [
    "py_compile",
    "compileall",
    "json.tool",
    "tokenize",
    "--collect-only",
    "--co",
    "--listTests",
    "--check",
    "--help",
    "--version",
];

/// Files beside the tests that the tests use.
const SUPPORT: [&str; 14] = [
    "helper", "helpers", "setup", "teardown", "fixture", "fixtures", "util", "utils", "common",
    "index", "config", "mocks", "global", "support",
];

/// A test by the name the common runners look for. A helper beside the tests (`tests/helpers.py`,
/// `conftest.py`, `tests/common/mod.rs`) is exercised by the tests that use it and is not one.
pub(crate) fn is_test_file(path: &str) -> bool {
    let path = path.replace('\\', "/");
    let mut parts = path.rsplit('/');
    let name = parts.next().unwrap_or(&path);
    let parent = parts.next().unwrap_or("");
    let grandparent = parts.next().unwrap_or("");
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    let named = stem == "test"
        || stem == "tests"
        || stem.starts_with("test_")
        || stem.starts_with("test-")
        || stem.ends_with("_test")
        || stem.ends_with("-test");
    match extension {
        "py" | "sh" => named,
        "go" => stem.ends_with("_test"),
        "rb" => named || stem.ends_with("_spec"),
        // Cargo builds every file directly in `tests/`, and every `tests/<name>/main.rs`, as a test.
        "rs" => parent == "tests" || (grandparent == "tests" && stem == "main"),
        // Mocha and node's own runner take whatever is in `test/`.
        "js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx" => {
            named
                || matches!(stem.rsplit_once('.'), Some((_, "test" | "spec")))
                || (matches!(parent, "test" | "tests" | "__tests__") && !SUPPORT.contains(&stem))
        }
        _ => false,
    }
}

/// Whether a command executes the test at `path`.
pub(crate) fn exercises(argv: &[String], path: &str) -> bool {
    let program = argv.first().map(|word| program_name(word));
    if matches!(program.as_deref(), Some("sh" | "bash" | "dash" | "zsh")) {
        if argv.iter().any(|word| word == "-n") {
            return false;
        }
        if let Some(at) = argv
            .iter()
            .position(|word| word.starts_with('-') && word.ends_with('c'))
        {
            // Each command of a script is one command.
            return argv.get(at + 1).is_some_and(|script| {
                script
                    .split(['\n', ';', '&', '|'])
                    .any(|command| runs(&words(command), path))
            });
        }
    }
    let all: Vec<&str> = argv.iter().map(String::as_str).collect();
    // The code of `python -c` is one argument with words of its own.
    let all = match all.iter().position(|word| *word == "-c") {
        Some(at) if at + 1 < all.len() => {
            let mut split = all[..=at].to_vec();
            split.extend(words(all[at + 1]));
            split
        }
        _ => all,
    };
    runs(&all, path)
}

fn words(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || "()\"',;".contains(c))
        .filter(|word| !word.is_empty())
        .collect()
}

fn runs(all: &[&str], path: &str) -> bool {
    // `NAME=value` in front of a program is not the program.
    let from = all
        .iter()
        .position(|word| word.starts_with(['-', '/', '.']) || !word.contains('='))
        .unwrap_or(all.len());
    let all = &all[from..];
    let Some(first) = all.first() else {
        return false;
    };
    let program = program_name(first);
    if READERS.contains(&program.as_str()) || all.iter().any(|word| NOT_EXECUTED.contains(word)) {
        return false;
    }
    if all.iter().any(|word| program_name(word) == "cargo") {
        return cargo(all, path);
    }
    let interpreter =
        program.starts_with("py") || matches!(program.as_str(), "node" | "deno" | "bun");
    if interpreter && all.contains(&"-c") && !all.contains(&"import") {
        return false;
    }
    if all.iter().any(|word| names(word, path)) {
        return true;
    }
    let runner = all.iter().enumerate().any(|(at, word)| {
        // `train.py --split test` names a data set and not a command.
        let value = interpreter && at > 0 && all[at - 1].starts_with('-');
        RUNNERS.contains(&program_name(word).as_str())
            || *word == "--test"
            || (at > 0 && !value && (*word == "test" || *word == "tests" || word.starts_with("test:")))
            // A project's own `run_tests.sh`, by its name.
            || (at <= 1 && program_name(word).split(['_', '-', '.']).any(|part| matches!(part, "test" | "tests")))
    });
    let elsewhere = all.iter().enumerate().any(|(at, word)| {
        let pattern = at > 0 && matches!(all[at - 1], "-k" | "-t");
        !pattern
            && (is_test_file(word.split("::").next().unwrap_or(word)) || names_a_test_module(word))
    });
    runner && !elsewhere
}

/// `tests.test_rule`, as `unittest` and `python -m` are given it.
fn names_a_test_module(word: &str) -> bool {
    !word.starts_with('-')
        && !word.contains(['/', '\\', '='])
        && word.split('.').any(|part| part.starts_with("test_"))
}

fn program_name(program: &str) -> String {
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let name = name.to_ascii_lowercase();
    name.strip_suffix(".exe")
        .or_else(|| name.strip_suffix(".cmd"))
        .map_or_else(|| name.clone(), str::to_string)
}

/// Whether a word is the file at `path`, from whatever directory, with pytest's `::test`, or as a module.
fn names(word: &str, path: &str) -> bool {
    let base = |text: &str| text.rsplit(['/', '\\']).next().unwrap_or(text).to_string();
    let word = word.split("::").next().unwrap_or(word);
    base(word) == base(path)
        || (names_a_test_module(word) && word.split('.').any(|part| part == target(path)))
}

/// What a test is called without its directory and extension; Cargo names `tests/a/main.rs` after `a`.
fn target(path: &str) -> &str {
    let mut parts = path.rsplit(['/', '\\']);
    let name = parts.next().unwrap_or(path);
    match name.rsplit_once('.') {
        Some(("main", "rs")) => parts.next().unwrap_or("main"),
        Some((stem, _)) => stem,
        None => name,
    }
}

/// `cargo test` runs every target, unless it is told which (`--test NAME`), or told not to run any.
fn cargo(all: &[&str], path: &str) -> bool {
    let own: Vec<&str> = all
        .iter()
        .copied()
        .take_while(|word| *word != "--")
        .collect();
    let nextest = own.windows(2).any(|pair| pair == ["nextest", "run"]);
    if !(own.contains(&"test") || own.contains(&"t") || nextest) || own.contains(&"--no-run") {
        return false;
    }
    let targets: Vec<&str> = own
        .windows(2)
        .filter(|pair| pair[0] == "--test")
        .map(|pair| pair[1])
        .chain(own.iter().filter_map(|word| word.strip_prefix("--test=")))
        .collect();
    let others = own.iter().any(|word| {
        matches!(
            *word,
            "--lib" | "--bins" | "--doc" | "--examples" | "--bin" | "--example"
        )
    });
    if targets.is_empty() {
        return !others || own.contains(&"--tests") || own.contains(&"--all-targets");
    }
    targets.contains(&target(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exercised(command: &str, path: &str) -> bool {
        let argv: Vec<String> = command.split(' ').map(str::to_string).collect();
        exercises(&argv, path)
    }

    #[test]
    fn a_test_is_known_by_its_name_and_a_helper_beside_it_is_not_one() {
        for test in [
            "tests/test_rule.py",
            "test_rule.py",
            "tests/stats.rs",
            "src/a_test.go",
            "src/a.test.js",
            "pkg/__tests__/a.ts",
            "spec/a_spec.rb",
            "test/rule.js",
            "tests/deep/main.rs",
            "test/test-a.js",
            "tests\\test_rule.py",
        ] {
            assert!(is_test_file(test), "{test}");
        }
        for other in [
            "rule.py",
            "src/latest.py",
            "tests/data.json",
            "contest/a.py",
            "tests/README",
            "tests/helpers.py",
            "tests/__init__.py",
            "tests/conftest.py",
            "tests/common/mod.rs",
            "src/lib.rs",
            "test/fixtures.js",
        ] {
            assert!(!is_test_file(other), "{other}");
        }
    }

    #[test]
    fn a_command_that_executes_the_test_counts() {
        for command in [
            "python3 tests/test_rule.py",
            "python tests/test_rule.py",
            "python3 -B test_rule.py",
            "python3 -m pytest -q",
            "python3 -m pytest tests/test_rule.py::test_a",
            "python3 -m unittest",
            "python3 -m unittest tests.test_rule",
            "python3 -m tests.test_rule",
            "pytest",
            "pytest tests",
            "python3 -m coverage run tests/test_rule.py",
            "env A=1 python3 tests/test_rule.py",
            "timeout 60 pytest",
            "uv run pytest",
            "python3 run_one.py tests/test_rule.py",
            "tests/test_rule.py",
            "make test",
            "tox",
        ] {
            assert!(exercised(command, "tests/test_rule.py"), "{command}");
        }
        assert!(exercises(
            &[
                "bash".into(),
                "-c".into(),
                "cd . && python3 tests/test_rule.py".into()
            ],
            "tests/test_rule.py"
        ));
        for command in [
            "cargo test --offline",
            "cargo test --test stats",
            "cargo nextest run",
            "cargo test --tests",
        ] {
            assert!(exercised(command, "tests/stats.rs"), "{command}");
        }
        for command in [
            "node --test",
            "node --test tests/a.test.js",
            "node tests/a.test.js",
            "npm test",
            "npx jest",
        ] {
            assert!(exercised(command, "tests/a.test.js"), "{command}");
        }
    }

    #[test]
    fn a_command_that_only_names_or_compiles_the_test_does_not() {
        for command in [
            "python3 experiment.py",
            "python3 -m py_compile tests/test_rule.py",
            "cat tests/test_rule.py",
            "python3 -m json.tool tests/test_rule.py",
            "grep test tests/test_rule.py",
            "ruff tests/test_rule.py",
            "pytest --collect-only",
            "pytest tests/test_other.py",
            "python3 -m unittest tests.test_other",
            "python3 test_rule_helper_x",
            "",
        ] {
            assert!(!exercised(command, "tests/test_rule.py"), "{command}");
        }
        for command in [
            "cargo build --tests",
            "cargo test --no-run",
            "cargo test --test other",
            "cargo test --lib",
            "cargo run --example check -- test",
        ] {
            assert!(!exercised(command, "tests/stats.rs"), "{command}");
        }
        for command in [
            "node --check tests/a.test.js",
            "node latest.js",
            "node --test tests/b.test.js",
        ] {
            assert!(!exercised(command, "tests/a.test.js"), "{command}");
        }
    }

    #[test]
    fn a_runner_is_known_behind_any_launcher() {
        let shell = |script: &str| {
            exercises(
                &["bash".into(), "-c".into(), script.into()],
                "tests/test_rule.py",
            )
        };
        assert!(shell("PYTHONPATH=src python3 -m pytest"));
        assert!(shell("(cd . && A=1 pytest -q)"));
        assert!(!shell("cat tests/test_rule.py; python3 experiment.py"));
        for command in [
            "uv run --frozen pytest",
            "poetry run -q pytest",
            "timeout -s KILL 60 pytest",
            "env -u NAME pytest",
            "python3 -m coverage run --source src -m pytest",
            "coverage run -m pytest",
            "python3 manage.py test",
            "bundle exec rspec",
            "rake test",
            "bazel test //...",
            "make -j4 test",
            "npm --silent test",
            "pytest -k test_other",
            "./run_tests.sh",
            "python3 run_tests.py",
            "npm run test:unit",
        ] {
            assert!(exercised(command, "tests/test_rule.py"), "{command}");
        }
        for command in [
            "npx jest --config jest.config.js",
            "npx mocha --require test/setup.js",
            "node --test",
        ] {
            assert!(exercised(command, "src/a.test.js"), "{command}");
        }
        assert!(exercised("cargo test --test deep", "tests/deep/main.rs"));
        assert!(!exercised(
            "python3 train.py --split test",
            "tests/test_rule.py"
        ));
        assert!(!exercised("npx mocha test/b.js", "test/a.js"));
        let code = |code: &str| {
            exercises(
                &["python3".into(), "-c".into(), code.into()],
                "tests/test_rule.py",
            )
        };
        assert!(code("import tests.test_rule as t; t.test_a()"));
        assert!(!code("print(open('tests/test_rule.py').read())"));
    }
}
