//! Helpers the integration tests of this crate share.
//!
//! Each test file is its own crate and includes this module with `mod common;`, so a helper one file
//! does not use would otherwise be reported as dead code there.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A fresh directory under the system temporary directory, removed when it goes out of scope.
/// The name carries the process id and a counter, so tests running in parallel never share one.
pub struct Temp(pub PathBuf);

impl Temp {
    /// Create the directory. `tag` only makes a leftover directory recognisable.
    pub fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "aporia-test-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("temp");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The flags that let a test run a project program on a platform that cannot isolate it.
///
/// On Linux a program runs inside the enforced view and the tests say nothing extra. Everywhere else
/// (macOS, Windows) the view cannot be built, a session refuses to run programs, and a person has to
/// choose to run them unisolated; the tests make that same explicit choice, and the record they read
/// says `DEGRADED`. A Linux machine whose kernel forbids user namespaces can do the same with
/// `APORIA_TEST_DEGRADED=1`; CI does not, and instead fails if it cannot isolate.
///
/// `APORIA_TEST_SECCOMP=allowlist` runs the same workflows under the strict default-deny system-call
/// filter, with hardening required, so that the three demonstrations (Python, Node, Rust) are the
/// measurement of whether ordinary tools survive it.
pub fn isolation_flags() -> Vec<String> {
    if view_expected() {
        if strict_seccomp() {
            vec![
                "--seccomp-profile".to_string(),
                "allowlist".to_string(),
                "--require-hardening".to_string(),
            ]
        } else {
            Vec::new()
        }
    } else {
        vec!["--allow-degraded-sandbox".to_string()]
    }
}

/// Whether this machine builds an enforced view (Linux namespaces, macOS Seatbelt) and the test run
/// has not asked to be degraded. Where it does not, the tests make the explicit choice to run
/// unisolated and the record says `DEGRADED`.
pub fn view_expected() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos"))
        && std::env::var_os("APORIA_TEST_DEGRADED").is_none()
}

/// Whether the instrument the sandbox's own binary runs (it is the launcher, so it needs no toolchain
/// exposed) is expected inside an enforced view: everywhere there is a view, Windows included.
pub fn instrument_view_expected() -> bool {
    cfg!(any(target_os = "linux", target_os = "macos", windows))
        && std::env::var_os("APORIA_TEST_DEGRADED").is_none()
}

/// The flags for an instrument that is the sandbox's own binary: the strict mode wherever a view is
/// expected (Windows included, where the degraded mode deliberately skips the container), and the
/// explicit permission to run unisolated only where none is.
pub fn instrument_flags() -> Vec<String> {
    if instrument_view_expected() {
        if strict_seccomp() && !cfg!(windows) {
            vec![
                "--seccomp-profile".to_string(),
                "allowlist".to_string(),
                "--require-hardening".to_string(),
            ]
        } else {
            Vec::new()
        }
    } else {
        vec!["--allow-degraded-sandbox".to_string()]
    }
}

/// Whether the strict filter was asked for by the environment.
pub fn strict_seccomp() -> bool {
    std::env::var("APORIA_TEST_SECCOMP").is_ok_and(|value| value == "allowlist")
}

/// What a finished `aporia` process left.
pub struct Ran {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Start the real binary: the sandbox's launcher is the binary itself, so only this shows a
/// program running under the real isolation.
pub fn aporia(args: &[String]) -> Ran {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_aporia"))
        .args(args)
        .output()
        .expect("run aporia");
    Ran {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Where a view is built, every program in the record ran inside it and none was refused.
pub fn assert_programs_were_isolated(journal: &str) {
    if view_expected() {
        assert!(
            journal.contains("isolation: isolation enforced"),
            "no command in the record says it ran isolated"
        );
        assert!(
            !journal.contains("DEGRADED") && !journal.contains("REFUSED"),
            "a command ran degraded or was refused"
        );
        if strict_seccomp() {
            assert!(
                journal.contains("\"seccomp_profile\":\"allowlist\""),
                "the strict profile was asked for and the record does not say it ran"
            );
        }
    } else {
        assert!(
            journal.contains("DEGRADED"),
            "an unisolated run must say so in the record"
        );
    }
}
