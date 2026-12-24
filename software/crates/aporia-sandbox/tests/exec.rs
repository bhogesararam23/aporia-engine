//! What execution promises: a real child, a real exit status, a bounded lifetime, a bounded
//! retained output whose digest is still over the whole stream, and an environment that does not
//! hand over credentials by default.

use aporia_sandbox::{ExecSpec, ExecStatus, Sandbox, is_sensitive_env};
#[cfg(target_os = "linux")]
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

mod common;
use common::Temp;

fn sandbox() -> (Temp, Sandbox) {
    let temp = Temp::new("work");
    let source = temp.path().join("source");
    std::fs::create_dir_all(&source).expect("source");
    std::fs::write(source.join("model.ap"), b"model x { }\n").expect("source file");
    let workspace = temp.path().join("workspace");
    let (sandbox, _) = Sandbox::create(&source, &workspace).expect("copy");
    (temp, sandbox)
}

fn fixture() -> &'static str {
    env!("CARGO_BIN_EXE_sandbox-fixture")
}

#[test]
fn a_child_is_captured_with_its_exit_status() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![
        fixture().to_string(),
        "echo".to_string(),
        "hello".to_string(),
    ]);

    let outcome = sandbox.exec(&spec);

    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert_eq!(outcome.exit_code, Some(0));
    assert_eq!(outcome.stdout.text.trim_end(), "hello");
    assert_eq!(outcome.stderr.text, "");
    assert_eq!(
        outcome.stdout.sha256,
        aporia_store::digest::sha256_hex(outcome.stdout.text.as_bytes()),
        "the digest does not cover the captured stream"
    );
    assert!(outcome.output_complete);
}

#[test]
fn a_nonzero_exit_is_an_observation_not_a_launch_failure() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![
        fixture().to_string(),
        "fail".to_string(),
        "7".to_string(),
    ]);

    let outcome = sandbox.exec(&spec);

    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert_eq!(outcome.exit_code, Some(7));
}

#[test]
fn a_hung_child_is_killed_and_reported_as_a_timeout() {
    let (_temp, sandbox) = sandbox();
    // Thirty seconds, not five: on this machine the first launch of a freshly linked fixture can
    // take seconds while Smart App Control evaluates it, and a five-second child would then be
    // indistinguishable from a child that ended on its own. Ten seconds is still far below the
    // child's lifetime and far above any plausible launch delay.
    let spec = ExecSpec::new(vec![
        fixture().to_string(),
        "sleep".to_string(),
        "30000".to_string(),
    ])
    .with_timeout(100);

    let outcome = sandbox.exec(&spec);

    assert_eq!(outcome.status, ExecStatus::Timeout, "{outcome:?}");
    assert_eq!(outcome.exit_code, None, "a killed child has no exit code");
    assert!(
        outcome.duration_ms < 10_000,
        "the timeout took {} ms, which is not a timeout",
        outcome.duration_ms
    );
}

#[test]
fn output_past_the_cap_is_truncated_but_the_digest_still_covers_it() {
    let (_temp, sandbox) = sandbox();
    let total = 2 * 1024 * 1024u64;
    let spec = ExecSpec::new(vec![
        fixture().to_string(),
        "emit".to_string(),
        total.to_string(),
    ])
    .with_output_limit(1024);

    let outcome = sandbox.exec(&spec);

    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert!(outcome.stdout.truncated, "the cap was not reported");
    let missing = format!("\n[{} bytes of output not kept]\n", total - 1024);
    let (head, tail) = outcome.stdout.text.split_once(&missing).expect("the gap");
    assert_eq!((head.len(), tail.len()), (512, 512));
    assert_eq!(
        outcome.stdout.bytes, total,
        "the count must be of the stream, not the retained prefix"
    );
    assert_eq!(
        outcome.stdout.sha256,
        aporia_store::digest::sha256_hex(&vec![b'x'; total as usize]),
        "the digest changed with the retention cap"
    );
}

#[test]
fn the_child_runs_in_the_workspace_with_an_explicit_environment() {
    let (_temp, sandbox) = sandbox();
    let root = sandbox.root().canonicalize().expect("canonical root");

    let cwd = sandbox.exec(&ExecSpec::new(vec![
        fixture().to_string(),
        "cwd".to_string(),
    ]));
    assert_eq!(
        PathBuf::from(cwd.stdout.text.trim())
            .canonicalize()
            .expect("child cwd"),
        root,
        "the child did not run in the sandbox"
    );

    let visible = sandbox.exec(
        &ExecSpec::new(vec![
            fixture().to_string(),
            "dump".to_string(),
            "VISIBLE".to_string(),
        ])
        .with_env("VISIBLE", "yes"),
    );
    assert_eq!(visible.stdout.text.trim(), "yes");

    let marker = sandbox.exec(&ExecSpec::new(vec![
        fixture().to_string(),
        "dump".to_string(),
        "APORIA_SANDBOX".to_string(),
    ]));
    assert_eq!(marker.stdout.text.trim(), "1");
}

#[test]
fn a_missing_program_is_a_launch_failure_with_a_reason() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec!["definitely-not-a-program-aporia".to_string()]);

    let outcome = sandbox.exec(&spec);

    assert!(
        matches!(outcome.status, ExecStatus::LaunchFailed(_)),
        "{outcome:?}"
    );
    assert_eq!(outcome.exit_code, None);
}

#[test]
fn credential_shaped_names_are_refused_the_environment() {
    for name in [
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "SECRET_TOKEN",
        "GITHUB_TOKEN",
        "DATABASE_PASSWORD",
        "AWS_CREDENTIAL",
        "MY_SECRET",
        "SSH_AUTH_SOCK",
        // One family, dropped as a unit: keeping only `GIT_CONFIG_COUNT` makes git exit 128.
        "GIT_CONFIG_COUNT",
        "GIT_CONFIG_KEY_0",
        "GIT_CONFIG_VALUE_0",
        "GIT_CONFIG_PARAMETERS",
        // Credentials that do not say so, or run their words together.
        "DATABASE_URL",
        "PRIMARY_DATABASE_URL",
        "REDIS_URL",
        "SENTRY_DSN",
        "PGPASSFILE",
        "KUBECONFIG",
        "NETRC",
        "APIKEY",
        "STRIPEAPIKEY",
        "GITLABTOKEN",
        "DB_PASSWD",
        "private_key",
        "npm_config_//registry.npmjs.org/:_authToken",
    ] {
        assert!(
            is_sensitive_env(name),
            "{name} was not treated as sensitive"
        );
    }
    for name in [
        "PATH",
        "HOME",
        "RUSTUP_HOME",
        "CARGO_HOME",
        "TEMP",
        "VISIBLE",
        "PWD",
        "LANG",
        // `KEY` and `TOKEN` as part of another word are not credentials.
        "MONKEY_PATCH",
        "KEYBOARD_LAYOUT",
        "TURKEY",
        "TOKENIZERS_PARALLELISM",
        "SECRETARY",
        "PYTHONHASHSEED",
    ] {
        assert!(!is_sensitive_env(name), "{name} was wrongly scrubbed");
    }
}

#[test]
fn a_cancelled_run_kills_the_child_and_says_cancelled() {
    let (_temp, sandbox) = sandbox();
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = std::sync::Arc::clone(&cancel);
    let setter = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(150));
        flag.store(true, Ordering::SeqCst);
    });
    let spec = ExecSpec::new(vec![
        fixture().to_string(),
        "sleep".to_string(),
        "10000".to_string(),
    ]);
    let started = std::time::Instant::now();
    let outcome = aporia_sandbox::exec_in_with_cancel(sandbox.root(), &spec, Some(&cancel));
    setter.join().expect("setter");
    assert_eq!(outcome.status, ExecStatus::Cancelled, "{outcome:?}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "the child was not killed promptly"
    );
}

#[test]
fn an_allowlisted_child_sees_only_listed_inherited_variables() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![fixture().to_string(), "env".to_string()])
        .with_env_allowlist(vec!["PATH".to_string()]);
    let outcome = sandbox.exec(&spec);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    // Windows names its variables case-insensitively and the child sees `Path`, not `PATH`.
    let mut names: Vec<String> = outcome
        .stdout
        .text
        .lines()
        .map(|name| {
            if cfg!(windows) {
                name.to_ascii_uppercase()
            } else {
                name.to_string()
            }
        })
        .collect();
    names.sort();
    assert_eq!(
        names,
        vec!["APORIA_SANDBOX".to_string(), "PATH".to_string()],
        "the child saw something outside the allowlist"
    );
}

#[test]
fn the_default_environment_is_the_parents_minus_credential_shaped_names() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![fixture().to_string(), "env".to_string()]);
    let outcome = sandbox.exec(&spec);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    let child: Vec<String> = outcome.stdout.text.lines().map(str::to_string).collect();
    let mut expected: Vec<String> = std::env::vars()
        .map(|(name, _)| name)
        .filter(|name| !is_sensitive_env(name))
        .collect();
    expected.push("APORIA_SANDBOX".to_string());
    expected.sort();
    let mut sorted_child = child.clone();
    sorted_child.sort();
    assert_eq!(
        sorted_child, expected,
        "the child inherited something the scrub was supposed to remove"
    );
}

#[cfg(unix)]
#[test]
fn a_process_killed_by_a_signal_reports_the_signal_not_an_exit_code() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![
        "sh".to_string(),
        "-c".to_string(),
        "kill -9 $$".to_string(),
    ])
    .with_env_allowlist(vec!["PATH".to_string()]);
    let outcome = sandbox.exec(&spec);
    assert_eq!(outcome.status, ExecStatus::Completed);
    assert_eq!(outcome.exit_code, None);
    assert_eq!(outcome.signal, Some(9));
    assert_eq!(outcome.ended_by(), "was terminated by signal 9 (SIGKILL)");
}

#[cfg(unix)]
#[test]
fn a_normal_exit_has_a_code_and_no_signal() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![
        "sh".to_string(),
        "-c".to_string(),
        "exit 3".to_string(),
    ])
    .with_env_allowlist(vec!["PATH".to_string()]);
    let outcome = sandbox.exec(&spec);
    assert_eq!(outcome.exit_code, Some(3));
    assert_eq!(outcome.signal, None);
    assert_eq!(outcome.ended_by(), "exited 3");
}

/// Whether a process that was started by a test is still alive. A process that has been killed but
/// not yet reaped (a zombie, which a container without an init leaves in place) does not count.
#[cfg(target_os = "linux")]
fn is_alive(pid: u32) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) => stat
            .rsplit_once(") ")
            .is_some_and(|(_, rest)| !rest.starts_with('Z') && !rest.starts_with('X')),
        Err(_) => false,
    }
}

/// Wait up to two seconds for a process to be gone (the kill is delivered before `exec` returns,
/// but the kernel finishes tearing the process down a moment later).
#[cfg(target_os = "linux")]
fn gone_soon(pid: u32) -> bool {
    for _ in 0..200 {
        if !is_alive(pid) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    false
}

#[cfg(target_os = "linux")]
fn recorded_pid(root: &Path) -> u32 {
    std::fs::read_to_string(root.join("grandchild.pid"))
        .expect("the script recorded its background process")
        .trim()
        .parse()
        .expect("a pid")
}

#[cfg(target_os = "linux")]
#[test]
fn a_timeout_ends_the_whole_process_tree_and_does_not_wait_for_the_pipes() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![
        "/bin/sh".to_string(),
        "-c".to_string(),
        // A worker holds the output pipes open and outlives its parent unless it is killed too.
        "sleep 600 & echo $! > grandchild.pid; wait".to_string(),
    ])
    .with_timeout(300);
    let started = std::time::Instant::now();
    let outcome = sandbox.exec(&spec);
    let took = started.elapsed();
    assert_eq!(outcome.status, ExecStatus::Timeout, "{outcome:?}");
    assert!(
        gone_soon(recorded_pid(sandbox.root())),
        "the grandchild survived the timeout"
    );
    // The two-second grace for open pipes used to be added to every timeout with descendants.
    assert!(took < std::time::Duration::from_millis(1_500), "{took:?}");
    assert!(outcome.output_complete, "{outcome:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn a_cancellation_ends_the_whole_process_tree() {
    let (_temp, sandbox) = sandbox();
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = std::sync::Arc::clone(&cancel);
    let setter = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        flag.store(true, Ordering::SeqCst);
    });
    let spec = ExecSpec::new(vec![
        "/bin/sh".to_string(),
        "-c".to_string(),
        "sleep 600 & echo $! > grandchild.pid; wait".to_string(),
    ]);
    let outcome = aporia_sandbox::exec_in_with_cancel(sandbox.root(), &spec, Some(&cancel));
    setter.join().expect("setter");
    assert_eq!(outcome.status, ExecStatus::Cancelled, "{outcome:?}");
    assert!(
        gone_soon(recorded_pid(sandbox.root())),
        "the grandchild survived the cancellation"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_command_that_exits_does_not_leave_background_work_running_in_the_workspace() {
    let (_temp, sandbox) = sandbox();
    let spec = ExecSpec::new(vec![
        "/bin/sh".to_string(),
        "-c".to_string(),
        // Exits at once, leaving a worker that holds stdout and would keep writing into the copy.
        "(sleep 600; echo late > late.txt) & echo $! > grandchild.pid; echo done".to_string(),
    ]);
    let started = std::time::Instant::now();
    let outcome = sandbox.exec(&spec);
    assert_eq!(outcome.status, ExecStatus::Completed, "{outcome:?}");
    assert_eq!(outcome.exit_code, Some(0));
    assert_eq!(outcome.stdout.text.trim(), "done");
    assert!(
        outcome.output_complete,
        "the streams did not reach EOF: {outcome:?}"
    );
    assert!(
        started.elapsed() < std::time::Duration::from_millis(1_500),
        "waited for a descendant's pipes"
    );
    assert!(
        gone_soon(recorded_pid(sandbox.root())),
        "the background process outlived the command"
    );
}

#[test]
fn the_allowlist_is_the_portable_set_plus_what_a_native_toolchain_cannot_be_found_without() {
    // #118: on Windows `rustc` finds `link.exe` through `%ProgramData%`, and measured on a runner
    // that one variable is all the MSVC lookup needed beyond the portable set. Everything else a
    // person might guess at (the user's profile, the Visual Studio and SDK variables) stays out.
    let names = aporia_sandbox::minimal_environment();
    for portable in [
        "PATH",
        "HOME",
        "LANG",
        "LC_ALL",
        "TMPDIR",
        "TEMP",
        "TMP",
        "SYSTEMROOT",
        "COMSPEC",
    ] {
        assert!(names.iter().any(|n| n == portable), "{portable}");
    }
    if cfg!(windows) {
        assert_eq!(aporia_sandbox::platform_environment(), ["ProgramData"]);
        assert!(names.iter().any(|n| n == "ProgramData"));
    } else {
        assert!(aporia_sandbox::platform_environment().is_empty());
        assert_eq!(names.len(), 9, "{names:?}");
    }
    for withheld in [
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "LIB",
        "INCLUDE",
        "VCINSTALLDIR",
        "WindowsSdkDir",
    ] {
        assert!(
            !names.iter().any(|n| n == withheld),
            "{withheld} must stay withheld"
        );
    }
}
