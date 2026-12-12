//! The two mechanisms against a real kernel, each in a child process because both are irreversible.
//! The test binary runs itself with `APORIA_HARDENING_CHILD` set; the parent only judges the output.
#![cfg(target_os = "linux")]

use aporia_hardening::landlock::{self, Grant, Rules};
use aporia_hardening::{Error, probe, seccomp};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;

fn set_no_new_privs() {
    // SAFETY: `PR_SET_NO_NEW_PRIVS` takes four integer arguments and no pointer.
    let result = unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) };
    assert_eq!(result, 0, "no_new_privs");
}

/// Run `mode` in a child of this test binary and return what it printed.
fn in_child(mode: &str, extra: &[&str]) -> String {
    let output = Command::new(std::env::current_exe().expect("exe"))
        .args(["--exact", "child_entry", "--nocapture", "--include-ignored"])
        .args(extra)
        .env("APORIA_HARDENING_CHILD", mode)
        .output()
        .expect("child runs");
    assert!(
        output.status.success(),
        "{mode} child failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

/// Not a test of its own: the entry point the parent tests run in a child. Ignored so a plain run
/// skips it; the parent passes `--include-ignored`.
#[test]
#[ignore = "entered only as a child of the tests below"]
#[allow(clippy::too_many_lines)]
fn child_entry() {
    let Ok(mode) = std::env::var("APORIA_HARDENING_CHILD") else {
        return;
    };
    let mut out = std::io::stdout();
    match mode.as_str() {
        "seccomp" => {
            set_no_new_privs();
            let before = seccomp::installed();
            let filter = seccomp::Program::denylist().expect("table");
            filter.apply().expect("apply");
            let after = seccomp::installed();
            writeln!(out, "before={before:?} after={after:?}").unwrap();
            for name in ["userns", "clone3", "io_uring", "keyctl"] {
                writeln!(out, "{name}={:?}", probe::attempt(name)).unwrap();
            }
            // An ordinary thread and a subprocess still work: the filter did not break the basics.
            let spawned = std::thread::spawn(|| 40 + 2).join().expect("thread");
            let echoed = Command::new("echo").arg("alive").output().expect("echo");
            writeln!(
                out,
                "thread={spawned} process={}",
                String::from_utf8_lossy(&echoed.stdout).trim()
            )
            .unwrap();
        }
        // The cost of the filter on the cheapest call there is, in nanoseconds per call, for the
        // profile in `APORIA_HARDENING_PROFILE` (`none` for no filter). `getppid` is the first entry
        // of nothing in particular: the allowlist's worst case is a call near the end of its list.
        "cost" => {
            set_no_new_privs();
            let profile = std::env::var("APORIA_HARDENING_PROFILE").unwrap_or_default();
            if profile != "none" {
                seccomp::Program::for_profile(seccomp::Profile::parse(&profile).expect("profile"))
                    .expect("table")
                    .apply()
                    .expect("apply");
            }
            let calls = 500_000_u32;
            let started = std::time::Instant::now();
            for _ in 0..calls {
                // SAFETY: `getppid` takes no arguments and cannot fail.
                std::hint::black_box(unsafe { libc::syscall(libc::SYS_getppid) });
            }
            let nanos = started.elapsed().as_nanos() / u128::from(calls);
            writeln!(out, "ns_per_call={nanos}").unwrap();
        }
        "unfiltered" => {
            for name in ["userns", "clone3", "io_uring", "keyctl"] {
                writeln!(out, "{name}={:?}", probe::attempt(name)).unwrap();
            }
        }
        "landlock" => {
            set_no_new_privs();
            let allowed = std::env::var("APORIA_HARDENING_ALLOWED").expect("allowed dir");
            let rules = Rules::new()
                .allow(Path::new(&allowed), Grant::ReadWrite)
                .allow(Path::new("/usr"), Grant::ReadOnly)
                .allow(Path::new("/bin"), Grant::ReadOnly)
                .allow(Path::new("/lib"), Grant::ReadOnly)
                .allow(Path::new("/lib64"), Grant::ReadOnly)
                .allow(Path::new("/does/not/exist"), Grant::ReadOnly);
            let applied = landlock::apply(&rules).expect("apply");
            writeln!(out, "applied={applied:?}").unwrap();
            let inside = Path::new(&allowed).join("new.txt");
            writeln!(
                out,
                "write_inside={:?}",
                std::fs::write(&inside, b"x").is_ok()
            )
            .unwrap();
            writeln!(out, "read_inside={:?}", std::fs::read(&inside).is_ok()).unwrap();
            let outside = std::env::var("APORIA_HARDENING_OUTSIDE").expect("outside dir");
            writeln!(
                out,
                "read_outside={:?}",
                std::fs::read_to_string(Path::new(&outside).join("secret.txt"))
                    .map_err(|e| e.kind())
            )
            .unwrap();
            writeln!(
                out,
                "write_outside={:?}",
                std::fs::write(Path::new(&outside).join("planted.txt"), b"x").map_err(|e| e.kind())
            )
            .unwrap();
            writeln!(
                out,
                "list_outside={:?}",
                std::fs::read_dir(&outside)
                    .map(|_| ())
                    .map_err(|e| e.kind())
            )
            .unwrap();
            writeln!(
                out,
                "write_usr={:?}",
                std::fs::write("/usr/planted", b"x").map_err(|e| e.kind())
            )
            .unwrap();
            writeln!(
                out,
                "read_usr={:?}",
                std::fs::read("/usr/bin/env").map(|b| !b.is_empty())
            )
            .unwrap();
        }
        other => panic!("unknown child mode {other}"),
    }
}

#[test]
fn the_filter_is_installed_the_probes_change_and_ordinary_work_continues() {
    let unfiltered = in_child("unfiltered", &[]);
    let filtered = in_child("seccomp", &[]);
    // The kernel's own answers: a nested user namespace is creatable and clone3 reaches the kernel
    // (EINVAL), which is what makes the filtered answers below the filter's and not the kernel's.
    assert!(unfiltered.contains("userns=Ok"), "{unfiltered}");
    assert!(
        !unfiltered.contains("clone3=Err(\"errno 38"),
        "{unfiltered}"
    );
    assert!(filtered.contains("before=(\"0\""), "{filtered}");
    assert!(
        filtered.contains("after=(\"2\", \"1\")"),
        "mode 2 with one filter: {filtered}"
    );
    assert!(filtered.contains("userns=Err(\"errno 1 "), "{filtered}");
    assert!(filtered.contains("clone3=Err(\"errno 38 "), "{filtered}");
    assert!(filtered.contains("io_uring=Err(\"errno 1 "), "{filtered}");
    assert!(filtered.contains("keyctl=Err(\"errno 1 "), "{filtered}");
    assert!(filtered.contains("thread=42 process=alive"), "{filtered}");
}

fn landlock_available() -> bool {
    match landlock::abi() {
        Ok(_) => true,
        Err(Error::Unsupported(reason)) => {
            assert!(
                std::env::var_os("APORIA_REQUIRE_LANDLOCK").is_none(),
                "APORIA_REQUIRE_LANDLOCK is set but: {reason}"
            );
            eprintln!("skipped: {reason}");
            false
        }
        Err(other) => panic!("{other}"),
    }
}

#[test]
fn landlock_confines_a_process_to_its_rules_and_reports_what_it_enforced() {
    if !landlock_available() {
        return;
    }
    let root = std::env::temp_dir().join(format!("aporia-landlock-{}", std::process::id()));
    let allowed = root.join("allowed");
    let outside = root.join("outside");
    std::fs::create_dir_all(&allowed).expect("allowed");
    std::fs::create_dir_all(&outside).expect("outside");
    std::fs::write(outside.join("secret.txt"), "canary").expect("secret");
    let output = Command::new(std::env::current_exe().expect("exe"))
        .args(["--exact", "child_entry", "--nocapture", "--include-ignored"])
        .env("APORIA_HARDENING_CHILD", "landlock")
        .env("APORIA_HARDENING_ALLOWED", &allowed)
        .env("APORIA_HARDENING_OUTSIDE", &outside)
        .output()
        .expect("child");
    let text = String::from_utf8_lossy(&output.stdout).to_string();
    assert!(
        output.status.success(),
        "{text}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(text.contains("write_inside=true"), "{text}");
    assert!(text.contains("read_inside=true"), "{text}");
    assert!(
        text.contains("read_outside=Err(PermissionDenied)"),
        "{text}"
    );
    assert!(
        text.contains("write_outside=Err(PermissionDenied)"),
        "{text}"
    );
    assert!(
        text.contains("list_outside=Err(PermissionDenied)"),
        "{text}"
    );
    assert!(text.contains("write_usr=Err(PermissionDenied)"), "{text}");
    assert!(text.contains("read_usr=Ok(true)"), "{text}");
    // A rule for a path that does not exist grants nothing and is reported as missing. (Other
    // entries may be missing too: `/lib64` does not exist on aarch64.)
    assert!(text.contains("\"/does/not/exist\""), "{text}");
    assert!(text.contains("missing: ["), "{text}");
    assert!(
        !outside.join("planted.txt").exists(),
        "the write outside must not have happened"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// What a filter costs per system call, measured and printed so the documentation can quote a number
/// that was seen. The bound is deliberately loose (a shared CI runner is noisy): it exists to catch a
/// filter that became a hundred times slower, not to rank profiles.
#[test]
fn the_filters_cost_per_call_is_measured() {
    let mut report = String::new();
    let mut costs = std::collections::HashMap::new();
    for profile in ["none", "denylist", "allowlist"] {
        let output = Command::new(std::env::current_exe().expect("exe"))
            .args(["--exact", "child_entry", "--nocapture", "--include-ignored"])
            .env("APORIA_HARDENING_CHILD", "cost")
            .env("APORIA_HARDENING_PROFILE", profile)
            .output()
            .expect("child runs");
        let text = String::from_utf8_lossy(&output.stdout).to_string();
        assert!(output.status.success(), "{profile}: {text}");
        let nanos: u128 = text
            .lines()
            .find_map(|line| line.strip_prefix("ns_per_call="))
            .and_then(|n| n.trim().parse().ok())
            .expect("a number");
        let _ = write!(report, "{profile}={nanos}ns ");
        costs.insert(profile, nanos);
    }
    eprintln!("getppid cost per call: {report}");
    assert!(costs["allowlist"] < costs["none"] * 50 + 20_000, "{report}");
}
