//! Which files are tests, and which commands run them.
//!
//! The question [`crate::check`] asks is narrow: a test was changed; did anything since *execute* it? A
//! command that only names the file (reads it, compiles it, formats it) does not count, which is how run 22
//! of #87 would otherwise have been called clean. Both answers go by the names the common runners use, so
//! both can be wrong about an unusual project; the verdict they feed says "nothing run since names it" and
//! not that the test fails.

/// Programs whose whole purpose is to run tests.
const RUNNERS: [&str; 14] = [
    "pytest", "py.test", "unittest", "nose2", "tox", "nox", "jest", "vitest", "mocha", "ava",
    "nextest", "ctest", "rspec", "phpunit",
];

/// A test by the name the common runners look for. A helper beside the tests (`tests/helpers.py`,
/// `conftest.py`, `tests/common/mod.rs`) is exercised by the tests that use it and is not one.
pub(crate) fn is_test_file(path: &str) -> bool {
    let path = path.replace('\\', "/");
    let (directory, name) = path.rsplit_once('/').unwrap_or(("", &path));
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    let parent = directory.rsplit('/').next().unwrap_or("");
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
        // Cargo builds every file directly in `tests/` as a test, and nothing below it.
        "rs" => parent == "tests",
        "js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx" => {
            named
                || parent == "__tests__"
                || matches!(stem.rsplit_once('.'), Some((_, "test" | "spec")))
        }
        _ => false,
    }
}

/// Whether a command executes the test at `path`: an interpreter is given the file, or a runner is started
/// that is not pointed at other files. A runner is taken at its word about what it discovers.
pub(crate) fn exercises(argv: &[String], path: &str) -> bool {
    let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
    runs(&argv, path)
}

fn runs(argv: &[&str], path: &str) -> bool {
    let Some((program, arguments)) = argv.split_first() else {
        return false;
    };
    let program = program_name(program);
    if names(argv[0], path) {
        return true;
    }
    if RUNNERS.contains(&program.as_str()) {
        return runner_takes(arguments, path);
    }
    match program.as_str() {
        // Programs that start another one.
        "env" | "time" | "timeout" | "nice" | "xvfb-run" | "npx" | "bunx" => {
            let rest = arguments
                .iter()
                .position(|word| {
                    !word.starts_with('-')
                        && !word.contains('=')
                        && !word.starts_with(|c: char| c.is_ascii_digit())
                })
                .map_or(&[][..], |at| &arguments[at..]);
            runs(rest, path)
        }
        "uv" | "poetry" | "pipenv" | "hatch" | "rye" | "pdm"
            if arguments.first() == Some(&"run") =>
        {
            runs(&arguments[1..], path)
        }
        "cargo" => cargo(arguments, path),
        "node" | "deno" | "bun" | "tsx" | "ts-node" => javascript(arguments, path),
        "ruby" | "perl" => !arguments.contains(&"-c") && interpreter(arguments, path),
        "sh" | "bash" | "dash" | "zsh" => shell(arguments, path),
        _ if program.starts_with("python") || program == "py" || program.starts_with("pypy") => {
            python(arguments, path)
        }
        "go" | "npm" | "pnpm" | "yarn" | "make" | "just" | "gradle" | "gradlew" | "mvn"
        | "mvnw" | "dotnet" => arguments.iter().any(|word| {
            *word == "test" || *word == "t" || word.starts_with("test:") || RUNNERS.contains(word)
        }),
        // A project's own `run_tests`, by its name.
        _ => {
            let stem = program.split('.').next().unwrap_or(&program);
            stem.split(['_', '-'])
                .any(|part| matches!(part, "test" | "tests"))
        }
    }
}

fn program_name(program: &str) -> String {
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let name = name.to_ascii_lowercase();
    name.strip_suffix(".exe")
        .or_else(|| name.strip_suffix(".cmd"))
        .map_or_else(|| name.clone(), str::to_string)
}

/// Whether a word is the file at `path`, whatever directory it is given from. pytest's `file::test` too.
fn names(word: &str, path: &str) -> bool {
    let base = |text: &str| text.rsplit(['/', '\\']).next().unwrap_or(text).to_string();
    base(word.split("::").next().unwrap_or(word)) == base(path)
}

fn stem(path: &str) -> &str {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// A runner that lists or is pointed only at other files does not run this one.
fn runner_takes(arguments: &[&str], path: &str) -> bool {
    if arguments.iter().any(|word| {
        matches!(
            *word,
            "--collect-only" | "--co" | "--listTests" | "--help" | "--version"
        )
    }) {
        return false;
    }
    let files: Vec<&&str> = arguments
        .iter()
        .filter(|word| !word.starts_with('-') && is_code(word))
        .collect();
    files.is_empty() || files.iter().any(|word| names(word, path))
}

fn is_code(word: &str) -> bool {
    let file = word.split("::").next().unwrap_or(word);
    matches!(
        file.rsplit_once('.'),
        Some((
            _,
            "py" | "js" | "mjs" | "cjs" | "jsx" | "ts" | "mts" | "cts" | "tsx" | "rb" | "sh"
        ))
    )
}

/// The script an interpreter is given, or a script that is itself given the test.
fn interpreter(arguments: &[&str], path: &str) -> bool {
    arguments
        .iter()
        .any(|word| !word.starts_with('-') && names(word, path))
}

fn python(arguments: &[&str], path: &str) -> bool {
    let mut words = arguments.iter().enumerate();
    while let Some((at, word)) = words.next() {
        let rest = &arguments[at + 1..];
        match *word {
            "-W" | "-X" => {
                words.next();
            }
            "-c" => {
                let code = rest.first().copied().unwrap_or("");
                return code.contains("import") && code.contains(stem(path));
            }
            "-m" => {
                let Some((module, rest)) = rest.split_first() else {
                    return false;
                };
                if *module == "coverage" && rest.first() == Some(&"run") {
                    return python(&rest[1..], path);
                }
                let last = module.rsplit('.').next().unwrap_or(module);
                if last == stem(path) {
                    return true;
                }
                // `unittest tests.test_rule` names modules, not files.
                let modules: Vec<&&str> =
                    rest.iter().filter(|word| !word.starts_with('-')).collect();
                return match *module {
                    "unittest" if !modules.is_empty() && modules[0] != &"discover" => {
                        modules.iter().any(|word| {
                            names(word, path) || word.split('.').any(|part| part == stem(path))
                        })
                    }
                    module => RUNNERS.contains(&module) && runner_takes(rest, path),
                };
            }
            word if word.starts_with('-') => {}
            _ => return interpreter(&arguments[at..], path),
        }
    }
    false
}

fn javascript(arguments: &[&str], path: &str) -> bool {
    if arguments
        .iter()
        .any(|word| matches!(*word, "--check" | "-c" | "check" | "fmt" | "lint"))
    {
        return false;
    }
    if arguments
        .iter()
        .any(|word| matches!(*word, "--test" | "test"))
    {
        return runner_takes(arguments, path);
    }
    interpreter(arguments, path)
}

fn shell(arguments: &[&str], path: &str) -> bool {
    if arguments.contains(&"-n") {
        return false;
    }
    if let Some(at) = arguments
        .iter()
        .position(|word| word.starts_with('-') && word.ends_with('c'))
    {
        return arguments.get(at + 1).is_some_and(|script| {
            script.split(['\n', ';', '&', '|']).any(|command| {
                let words: Vec<&str> = command
                    .split_whitespace()
                    .map(|word| word.trim_matches(['"', '\'']))
                    .collect();
                runs(&words, path)
            })
        });
    }
    interpreter(arguments, path)
}

/// `cargo test` runs every target, unless it is told which (`--test NAME`), or told not to run any.
fn cargo(arguments: &[&str], path: &str) -> bool {
    let own: Vec<&str> = arguments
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
    targets.contains(&stem(path))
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
}
