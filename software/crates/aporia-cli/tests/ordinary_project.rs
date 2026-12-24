//! A project nobody prepared for the agent (#144), through the real binary: links, directories with
//! confusing names, and programs that need what their developer installed.

use aporia_store::Json;
use std::path::Path;

mod common;
use common::{Ran, Temp, aporia, isolation_flags};

/// What an investigation of a project left behind.
struct Ended {
    ran: Ran,
    /// Each completed tool call: its name and the text the model read.
    results: Vec<(String, String)>,
    report: String,
    journal: String,
    kept_modules: bool,
}

impl Ended {
    /// The texts the model read from the calls of one tool.
    fn read(&self, tool: &str) -> Vec<&str> {
        self.results
            .iter()
            .filter(|(name, _)| name == tool)
            .map(|(_, text)| text.as_str())
            .collect()
    }
}

/// A scripted investigation of `project` that has `programs` approved and then makes `calls`, each a tool
/// name and its arguments as JSON.
fn investigate(project: &Path, programs: &[&str], calls: &[(&str, String)]) -> Ended {
    investigate_with(project, programs, calls, &[])
}

fn investigate_with(
    project: &Path,
    programs: &[&str],
    calls: &[(&str, String)],
    more: &[&str],
) -> Ended {
    let list = programs
        .iter()
        .map(|program| format!("\"{program}\""))
        .collect::<Vec<_>>()
        .join(",");
    let plan = format!(
        r#"{{"objective":"o","gaps":[{{"id":"G1","title":"t","priority":"critical","why":"w","condition":"c","evidence":["F1"]}}],"tasks":[{{"id":"T1","title":"t","question":"q","gap_ids":["G1"],"depends_on":[],"method":"m","expected_evidence":"e","success_criteria":"s","estimated_cost":"c","risk":"r"}}],"scope":{{"allow_exec":[{list}],"allow_write":true,"max_turns":20,"max_tool_calls":30,"timeout_ms":600000}},"success_criteria":"s"}}"#
    );
    let finish = r#"{"summary":"s","next_steps":[],"unresolved":["u"]}"#.to_string();
    let mut all = vec![("list_files", "{}".to_string()), ("propose_plan", plan)];
    all.extend(calls.iter().cloned());
    // The first close can be refused when nothing ran after a change.
    all.extend([("finish", finish.clone()), ("finish", finish)]);
    let responses: Vec<String> = all
        .iter()
        .enumerate()
        .map(|(index, (name, arguments))| {
            format!(
                r#"{{"content":null,"tool_calls":[{{"id":"c{index}","name":"{name}","arguments":{arguments}}}]}}"#
            )
        })
        .collect();
    let work = Temp::new("ordinary");
    let transcript = work.path().join("transcript.json");
    std::fs::write(
        &transcript,
        format!(r#"{{"responses":[{}]}}"#, responses.join(",")),
    )
    .expect("transcript");
    let mut flags: Vec<String> = [
        "agent",
        &project.display().to_string(),
        "--objective",
        "o",
        "--allow-write",
        "--batch",
        "--provider",
        &format!("scripted:{}", transcript.display()),
        "--workdir",
        &work.path().join("inv").display().to_string(),
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    for program in programs {
        flags.extend(["--allow-exec".to_string(), (*program).to_string()]);
    }
    flags.extend(more.iter().map(ToString::to_string));
    flags.extend(isolation_flags());
    let ran = aporia(&flags);
    let record = std::fs::read_dir(work.path().join("inv"))
        .unwrap_or_else(|_| panic!("no record: {}", ran.stderr))
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .next()
        .expect("a record");
    let journal = std::fs::read_to_string(record.join("journal.jsonl")).expect("journal");
    let mut results = Vec::new();
    for line in journal.lines() {
        let event = Json::parse(line).expect("an event");
        if event.get("kind").and_then(Json::as_str) != Some("tool.completed") {
            continue;
        }
        let text = |key: &str| {
            event
                .get("payload")
                .and_then(|payload| payload.get(key))
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_string()
        };
        results.push((text("name"), text("text")));
    }
    let report = std::fs::read_to_string(record.join("report.md")).unwrap_or_default();
    Ended {
        ran,
        results,
        report,
        journal,
        kept_modules: record.join("workspace/node_modules").exists(),
    }
}

#[test]
fn a_source_directory_called_target_is_part_of_the_project() {
    let temp = Temp::new("target");
    let project = temp.path().join("project");
    std::fs::create_dir_all(project.join("src/target")).expect("directories");
    std::fs::write(project.join("src/target/index.js"), "exports.x = 1;\n").expect("file");

    let ended = investigate(
        &project,
        &[],
        &[("read_file", r#"{"path":"src/target/index.js"}"#.to_string())],
    );

    let read = ended.read("read_file");
    assert!(read[0].contains("exports.x"), "{read:?}");
    // Nothing to say about an ordinary project, so nothing is said.
    assert!(!ended.journal.contains("\"notes\""), "{}", ended.journal);
    assert!(!ended.report.contains("The project as it was run"));
    assert_eq!(ended.ran.code, Some(0), "{}", ended.ran.stderr);
}

#[cfg(unix)]
#[test]
fn a_project_with_links_is_investigated_and_what_was_left_out_is_said() {
    use std::os::unix::fs::symlink;
    let temp = Temp::new("links");
    let project = temp.path().join("project");
    std::fs::create_dir_all(&project).expect("directory");
    std::fs::write(project.join("AGENTS.md"), "be kind\n").expect("file");
    symlink("AGENTS.md", project.join("CLAUDE.md")).expect("link");
    symlink("/etc/hostname", project.join("host")).expect("link");

    let ended = investigate(
        &project,
        &[],
        &[
            ("read_file", r#"{"path":"CLAUDE.md"}"#.to_string()),
            (
                "write_file",
                r#"{"path":"CLAUDE.md","content":"be rude\n"}"#.to_string(),
            ),
        ],
    );

    let read = ended.read("read_file");
    assert!(read[0].contains("be kind"), "{read:?}");
    let refused = ended.read("write_file")[0];
    assert!(refused.contains("the file is `AGENTS.md`"), "{refused}");
    for told in [&ended.ran.stdout, &ended.report, &ended.journal] {
        assert!(
            told.contains("host: it is a link out of the project"),
            "{told}"
        );
    }
    assert_eq!(
        std::fs::read_to_string(project.join("AGENTS.md")).expect("file"),
        "be kind\n"
    );
}

/// The first of `names` that runs here.
fn installed(names: &[&'static str]) -> Option<&'static str> {
    names.iter().copied().find(|name| {
        std::process::Command::new(name)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    })
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("directory");
    std::fs::write(path, text).expect("file");
}

#[test]
fn a_python_program_gets_the_projects_environment_and_the_changed_code() {
    let Some(python) = installed(&["python3", "python"]) else {
        eprintln!("skipped: this machine has no python interpreter");
        return;
    };
    let temp = Temp::new("venv");
    let project = temp.path().join("project");
    write(&project.join("src/ours/__init__.py"), "answer = 1\n");
    write(
        &project.join("check.py"),
        "import ours, theirs\nprint('ours', ours.answer, 'theirs', theirs.answer)\n",
    );
    let made = std::process::Command::new(python)
        .args(["-m", "venv", "--without-pip", ".venv"])
        .current_dir(&project)
        .output()
        .expect("venv");
    if !made.status.success() {
        eprintln!("skipped: this python cannot make an environment");
        return;
    }
    let own = project
        .join(".venv")
        .join(if cfg!(windows) { "Scripts" } else { "bin" })
        .join("python");
    let packages = std::process::Command::new(own)
        .args([
            "-c",
            "import sysconfig; print(sysconfig.get_path('purelib'))",
        ])
        .output()
        .expect("the environment's python");
    let packages = String::from_utf8(packages.stdout).expect("a path");
    let packages = Path::new(packages.trim());
    // A dependency only this environment has, and an editable install of the project itself.
    write(
        &packages.join("theirs.py"),
        "answer = 'from the environment'\n",
    );
    let source = project.join("src").canonicalize().expect("source");
    let source = source.display().to_string();
    write(
        &packages.join("_ours.pth"),
        &format!("{}\n", source.strip_prefix(r"\\?\").unwrap_or(&source)),
    );
    // The change has another length on purpose: Python takes its cached bytecode for a file of the same size
    // written in the same second, which a scripted model manages and a real one does not.
    // `python` is what the environment calls its interpreter on every platform.
    let check = r#"{"argv":["python","check.py"]}"#.to_string();

    let ended = investigate(
        &project,
        &["python"],
        &[
            ("run_command", check.clone()),
            (
                "write_file",
                r#"{"path":"src/ours/__init__.py","content":"answer = 2222\n"}"#.to_string(),
            ),
            ("run_command", check),
        ],
    );

    let ran = ended.read("run_command");
    assert!(
        ran[0].contains("ours 1 theirs from the environment"),
        "{ran:?}"
    );
    assert!(
        ran[1].contains("ours 2222 theirs"),
        "the original was measured and not the change: {ran:?}"
    );
    // Said before the plan was approved, and with the approval.
    let said = "which they can read and not change";
    assert_eq!(
        ended.ran.stdout.matches(said).count(),
        2,
        "{}",
        ended.ran.stdout
    );
}

#[test]
fn a_node_program_gets_a_copy_of_node_modules_that_the_record_does_not_keep() {
    if installed(&["node"]).is_none() {
        eprintln!("skipped: this machine has no node");
        return;
    }
    let temp = Temp::new("modules");
    let project = temp.path().join("project");
    write(
        &project.join("package.json"),
        r#"{"dependencies":{"dep":"1"}}"#,
    );
    write(
        &project.join("check.js"),
        "console.log('dep', require('dep'));\nrequire('fs').writeFileSync('node_modules/.cache', 'x');\n",
    );
    write(
        &project.join("node_modules/dep/index.js"),
        "module.exports = 7;\n",
    );

    let check = [("run_command", r#"{"argv":["node","check.js"]}"#.to_string())];
    let without = investigate_with(&project, &["node"], &check, &["--no-dependencies"]);
    let failed = without.read("run_command");
    assert!(failed[0].contains("Cannot find module 'dep'"), "{failed:?}");
    let ended = investigate(&project, &["node"], &check);

    let ran = ended.read("run_command");
    assert!(ran[0].contains("dep 7"), "{ran:?}");
    assert!(
        !project.join("node_modules/.cache").exists(),
        "the project's own node_modules was written to"
    );
    assert!(ended.journal.contains("dependencies.copied"));
    assert!(!ended.kept_modules, "the record kept node_modules");
}

#[test]
fn a_failing_suite_says_what_failed_however_long_its_build_was() {
    let Some(python) = installed(&["python3", "python"]) else {
        eprintln!("skipped: this machine has no python interpreter");
        return;
    };
    let temp = Temp::new("long");
    let project = temp.path().join("project");
    // The shape of `cargo test`: a long build on stderr, the results on stdout.
    write(
        &project.join("suite.py"),
        "import sys, time\nfor n in range(3000):\n    print('Compiling part', n, file=sys.stderr)\nfor n in range(3000):\n    print('test', n, 'ok')\nprint('failures: the_one_that_matters', flush=True)\nprint('error: test failed', file=sys.stderr, flush=True)\nif len(sys.argv) > 1:\n    time.sleep(60)\nsys.exit(1)\n",
    );
    let ended = investigate(
        &project,
        &[python],
        &[
            (
                "run_command",
                format!(r#"{{"argv":["{python}","suite.py"]}}"#),
            ),
            (
                "run_command",
                format!(r#"{{"argv":["{python}","suite.py","hang"],"timeout_ms":3000}}"#),
            ),
        ],
    );
    for ran in ended.read("run_command") {
        for expected in [
            "Compiling part 0",
            "error: test failed",
            "test 0 ok",
            "failures: the_one_that_matters",
            "bytes not shown]",
        ] {
            assert!(ran.contains(expected), "no `{expected}` in {ran}");
        }
        assert!(ran.len() < 8000, "{}", ran.len());
    }
}

/// Run one real command in `directory` and require that it worked.
fn fetch(directory: &Path, argv: &[&str]) {
    std::fs::create_dir_all(directory).expect("directory");
    let output = std::process::Command::new(argv[0])
        .args(&argv[1..])
        .current_dir(directory)
        .output()
        .unwrap_or_else(|error| panic!("{argv:?}: {error}"));
    assert!(
        output.status.success(),
        "{argv:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// One command given to the model's scripted stand-in, and what it was answered.
fn answered(project: &Path, argv: &[&str]) -> String {
    let words: Vec<String> = argv.iter().map(|word| format!("{word:?}")).collect();
    let ended = investigate(
        project,
        &[argv[0]],
        &[(
            "run_command",
            format!(r#"{{"argv":[{}],"timeout_ms":300000}}"#, words.join(",")),
        )],
    );
    ended.read("run_command").join("\n")
}

// The three below fetch published packages, each with the ordinary tool of its registry, and run them through
// the binary without the network. By hand:
// `cargo test --release -p aporia-cli --test ordinary_project -- --ignored`

#[test]
#[ignore = "needs the internet and python"]
fn a_real_python_package_runs_its_own_tests() {
    let temp = Temp::new("pypi");
    let archive = [
        "pip",
        "download",
        "--no-deps",
        "--no-binary=:all:",
        "uncertainties==3.2.2",
    ];
    fetch(temp.path(), &archive);
    fetch(temp.path(), &["tar", "xzf", "uncertainties-3.2.2.tar.gz"]);
    let project = temp.path().join("uncertainties-3.2.2");
    fetch(&project, &["python3", "-m", "venv", ".venv"]);
    fetch(
        &project,
        &[
            ".venv/bin/pip",
            "install",
            "-q",
            "-e",
            ".",
            "pytest",
            "numpy",
        ],
    );

    let ran = answered(&project, &["pytest", "-q", "-W", "ignore"]);
    assert!(ran.contains(" passed in "), "{ran}");
    let place = answered(
        &project,
        &[
            "python",
            "-c",
            "import uncertainties, numpy; print(uncertainties.__file__, numpy.__file__)",
        ],
    );
    let (ours, theirs) = place
        .split_once("stdout:\n")
        .and_then(|(_, paths)| paths.trim().split_once(' '))
        .unwrap_or_else(|| panic!("{place}"));
    assert!(ours.contains("/workspace/uncertainties/"), "{ours}");
    assert!(theirs.contains("/.venv/lib/"), "{theirs}");
}

#[test]
#[ignore = "needs the internet and node"]
fn a_real_node_package_is_found() {
    let temp = Temp::new("npm");
    let project = temp.path().join("project");
    write(
        &project.join("package.json"),
        r#"{"name":"project","private":true}"#,
    );
    fetch(
        &project,
        &["npm", "install", "--silent", "simple-statistics@7.9.3"],
    );
    write(
        &project.join("check.js"),
        "console.log('mean', require('simple-statistics').mean([1, 2, 6]));\n",
    );
    let ran = answered(&project, &["node", "check.js"]);
    assert!(ran.contains("mean 3"), "{ran}");
}

#[test]
#[ignore = "needs the internet and cargo"]
fn a_real_crate_is_built_without_the_network() {
    let temp = Temp::new("crates");
    let project = temp.path().join("project");
    write(
        &project.join("Cargo.toml"),
        "[package]\nname = \"project\"\nversion = \"0.0.0\"\nedition = \"2021\"\n[dependencies]\napprox = \"0.5\"\n[workspace]\n",
    );
    write(
        &project.join("src/lib.rs"),
        "#[test]\nfn close() {\n    approx::assert_relative_eq!(0.1 + 0.2, 0.3);\n}\n",
    );
    fetch(&project, &["cargo", "fetch", "--quiet"]);
    let ran = answered(&project, &["cargo", "test", "--lib"]);
    assert!(ran.contains("1 passed; 0 failed"), "{ran}");
}
