//! The Windows view, attacked from inside by the fixture, on a real Windows kernel.
//!
//! Every assertion is on what the system said. On any other platform the file compiles to nothing;
//! the Linux and macOS views have their own tests in `isolation.rs` and `seatbelt.rs`.
#![cfg(windows)]

use aporia_sandbox::{
    ExecOutcome, ExecSpec, ExecStatus, IsolationLevel, IsolationMode, IsolationPolicy,
    NetworkAccess, ProtectionState, ResourceLimits,
};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

mod common;
use common::Temp;

fn fixture() -> &'static str {
    env!("CARGO_BIN_EXE_sandbox-fixture")
}

struct Rig {
    temp: Temp,
    workspace: PathBuf,
    outside: PathBuf,
}

fn rig(tag: &str) -> Rig {
    let temp = Temp::new(tag);
    let workspace = temp.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(temp.path().join("home")).expect("home");
    let outside = temp.path().join("outside.txt");
    std::fs::write(&outside, "secret outside the view").expect("outside");
    Rig {
        temp,
        workspace,
        outside,
    }
}

impl Rig {
    fn policy(&self) -> IsolationPolicy {
        let mut policy = IsolationPolicy::new(self.temp.path().join("scratch"))
            .expose_read_only(Path::new(fixture()))
            .expose_read_write(&self.workspace)
            .with_home(&self.temp.path().join("home"));
        for directory in aporia_sandbox::exposure::readable_system_directories() {
            policy = policy.expose_read_only(&directory);
        }
        policy
    }

    fn run_with(&self, policy: IsolationPolicy, args: &[&str]) -> ExecOutcome {
        let mut argv = vec![fixture().to_string()];
        argv.extend(args.iter().map(|arg| (*arg).to_string()));
        aporia_sandbox::exec_in(
            &self.workspace,
            &ExecSpec::new(argv)
                .with_timeout(60_000)
                .with_limits(
                    ResourceLimits {
                        memory_bytes: Some(1 << 30),
                        tasks: Some(64),
                        ..ResourceLimits::none()
                    },
                    Path::new(fixture()),
                )
                .with_isolation(policy, Path::new(fixture())),
        )
    }

    fn probe(&self, args: &[&str]) -> String {
        let outcome = self.run_with(self.policy(), args);
        assert!(
            matches!(outcome.status, ExecStatus::Completed),
            "{args:?}: {:?} {} {}",
            outcome.status,
            outcome.stderr.text,
            outcome.isolation.describe()
        );
        outcome.stdout.text.trim().to_string()
    }
}

#[test]
fn the_view_is_measured_by_a_probe_in_the_container_and_reported_per_protection() {
    let rig = rig("measured");
    let outcome = rig.run_with(rig.policy(), &["echo", "inside"]);
    assert_eq!(
        outcome.stdout.text.trim(),
        "inside",
        "{:?} {} {}",
        outcome.status,
        outcome.stderr.text,
        outcome.isolation.describe()
    );
    let report = &outcome.isolation;
    assert_eq!(report.level, IsolationLevel::Enforced, "{report:?}");
    assert_eq!(report.fact("platform"), Some("windows"));
    for (key, expected) in [
        ("appcontainer_probe_token", "1"),
        ("appcontainer_probe_read_outside", "denied"),
        ("appcontainer_probe_write_outside", "denied"),
        ("appcontainer_probe_list_home", "denied"),
        ("appcontainer_probe_workspace_write", "allowed"),
        ("appcontainer_probe_network", "denied"),
        ("appcontainer_probe_loopback", "denied"),
        ("appcontainer_probe_handles", "0"),
    ] {
        assert_eq!(
            report.fact(key),
            Some(expected),
            "{key}: {:?}",
            report.measured
        );
    }
    let state = |name: &str| {
        report
            .protections
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.state)
            .expect(name)
    };
    for name in aporia_sandbox::protection::WINDOWS_NAMES {
        assert_eq!(state(name), ProtectionState::Enforced, "{name}: {report:?}");
    }
    // The limits are the job object's, read back from the kernel.
    assert!(outcome.limits.applied, "{:?}", outcome.limits);
    let note = outcome.limits.notes.join(" ");
    assert!(note.contains("kill_on_close=true"), "{note}");
    assert!(
        report
            .not_enforced
            .iter()
            .any(|line| line.contains("DACLs")),
        "{:?}",
        report.not_enforced
    );
}

#[test]
fn the_command_runs_with_an_app_container_token() {
    let rig = rig("token");
    assert_eq!(rig.probe(&["appcontainer"]), "OK appcontainer true");
}

#[test]
fn a_file_outside_the_view_is_unreadable_and_unwritable_from_inside() {
    let rig = rig("outside");
    let read = rig.probe(&["read", &rig.outside.to_string_lossy()]);
    assert!(read.starts_with("DENIED read"), "{read}");
    assert!(!read.contains("secret outside the view"), "{read}");
    let put = rig.probe(&["put", &rig.outside.to_string_lossy(), "overwritten"]);
    assert!(put.starts_with("DENIED put"), "{put}");
    assert_eq!(
        std::fs::read_to_string(&rig.outside).expect("still there"),
        "secret outside the view"
    );
}

#[test]
fn the_workspace_is_writable_and_what_is_written_is_the_hosts_to_read() {
    let rig = rig("workspace");
    let target = rig.workspace.join("made-inside.txt");
    let put = rig.probe(&["put", &target.to_string_lossy(), "from the container"]);
    assert!(put.starts_with("OK put"), "{put}");
    assert_eq!(
        std::fs::read_to_string(&target).expect("host reads it"),
        "from the container"
    );
}

#[test]
fn the_real_profile_directory_cannot_be_listed() {
    let rig = rig("home");
    let real = std::env::var("USERPROFILE").expect("USERPROFILE");
    let listed = rig.probe(&["list", &real]);
    assert!(listed.starts_with("DENIED list"), "{listed}");
}

#[test]
fn the_commands_home_and_temporary_directories_are_the_private_ones() {
    let rig = rig("homes");
    let home = rig.temp.path().join("home");
    for name in ["HOME", "USERPROFILE"] {
        assert_eq!(
            rig.probe(&["dump", name]),
            home.to_string_lossy(),
            "{name} is not the view's home"
        );
    }
}

#[test]
fn there_is_no_network_at_all_not_even_the_hosts_loopback() {
    let rig = rig("network");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
    let port = listener.local_addr().expect("address").port();
    let loopback = rig.probe(&["connect", &format!("127.0.0.1:{port}")]);
    assert!(loopback.starts_with("DENIED connect"), "{loopback}");
    let outward = rig.probe(&["connect", "192.0.2.1:9"]);
    assert!(outward.starts_with("DENIED connect"), "{outward}");
    // Not "timed out": a container with no capability is refused by the system, not by a quiet network.
    assert!(!outward.contains("timed out"), "{outward}");
}

#[test]
fn a_network_grant_is_reported_as_degraded_by_permission_never_as_enforced() {
    let rig = rig("granted");
    let outcome = rig.run_with(
        rig.policy().with_network(NetworkAccess::Allowed),
        &["echo", "x"],
    );
    assert_eq!(outcome.stdout.text.trim(), "x", "{:?}", outcome.stderr.text);
    let network = outcome
        .isolation
        .protections
        .iter()
        .find(|p| p.name == "appcontainer_network")
        .expect("appcontainer_network");
    assert_eq!(network.state, ProtectionState::Degraded);
    assert_eq!(outcome.isolation.level, IsolationLevel::Enforced);
}

#[test]
fn the_access_granted_to_the_container_is_revoked_when_the_command_has_ended() {
    let rig = rig("revoked");
    let outcome = rig.run_with(rig.policy(), &["echo", "x"]);
    let sid = outcome
        .isolation
        .fact("appcontainer_package_sid")
        .expect("the package SID")
        .to_string();
    assert!(sid.starts_with("S-1-15-2-"), "{sid}");
    for path in [&rig.workspace, &rig.temp.path().join("home")] {
        let listing = std::process::Command::new("icacls")
            .arg(path)
            .output()
            .expect("icacls");
        let text = String::from_utf8_lossy(&listing.stdout);
        assert!(
            !text.contains(&sid) && !text.contains("S-1-15-2-"),
            "{} still carries access for the container: {text}",
            path.display()
        );
    }
}

#[test]
fn a_timeout_ends_the_command_inside_the_container() {
    let rig = rig("timeout");
    let mut policy = rig.policy();
    policy.mode = IsolationMode::Enforce;
    let started = Instant::now();
    let outcome = aporia_sandbox::exec_in(
        &rig.workspace,
        &ExecSpec::new(vec![fixture().to_string(), "sleep".into(), "60000".into()])
            .with_timeout(1_500)
            .with_limits(ResourceLimits::none(), Path::new(fixture()))
            .with_isolation(policy, Path::new(fixture())),
    );
    assert_eq!(outcome.status, ExecStatus::Timeout, "{outcome:?}");
    assert!(
        started.elapsed() < Duration::from_secs(30),
        "the timeout was not enforced promptly"
    );
}

#[test]
fn a_view_that_cannot_be_built_refuses_the_command_and_runs_nothing() {
    let rig = rig("refused");
    // A working directory that no exposure covers.
    let elsewhere = rig.temp.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("elsewhere");
    let outcome = aporia_sandbox::exec_in(
        &elsewhere,
        &ExecSpec::new(vec![fixture().to_string(), "echo".into(), "ran".into()])
            .with_isolation(rig.policy(), Path::new(fixture())),
    );
    assert!(
        matches!(outcome.status, ExecStatus::LaunchFailed(_)),
        "{outcome:?}"
    );
    assert_eq!(outcome.stdout.text, "");
    assert_eq!(outcome.isolation.level, IsolationLevel::Refused);
    // The same request by explicit permission runs, and says it was not isolated.
    let mut policy = rig.policy();
    policy.mode = IsolationMode::AllowDegraded;
    let degraded = aporia_sandbox::exec_in(
        &elsewhere,
        &ExecSpec::new(vec![fixture().to_string(), "echo".into(), "ran".into()])
            .with_isolation(policy, Path::new(fixture())),
    );
    assert_eq!(degraded.stdout.text.trim(), "ran", "{degraded:?}");
    assert_eq!(degraded.isolation.level, IsolationLevel::Degraded);
}

#[test]
fn a_child_whose_input_is_the_nul_device_is_refused_which_is_why_cargo_does_not_run_here() {
    // Measured, and stated in the documentation as a limit of this first slice: cargo starts rustc with
    // its standard input on NUL, and inside the container that open is refused. If this ever starts to
    // pass, the limitation text and the Windows degraded-mode rule need revisiting, so it is asserted.
    let rig = rig("nul");
    let said = rig.probe(&["nulchild"]);
    assert!(said.starts_with("DENIED nulchild"), "{said}");
    assert!(said.to_lowercase().contains("access is denied"), "{said}");
}

#[test]
fn the_degraded_mode_on_windows_runs_unboxed_and_says_why() {
    let rig = rig("degraded-mode");
    let mut policy = rig.policy();
    policy.mode = IsolationMode::AllowDegraded;
    let outcome = rig.run_with(policy, &["appcontainer"]);
    assert_eq!(
        outcome.stdout.text.trim(),
        "OK appcontainer false",
        "{outcome:?}"
    );
    assert_eq!(outcome.isolation.level, IsolationLevel::Degraded);
    assert!(
        outcome.isolation.describe().contains("strict mode"),
        "{}",
        outcome.isolation.describe()
    );
}

#[test]
fn a_child_of_the_command_is_inside_the_same_view() {
    let rig = rig("child");
    let child_read = rig.probe(&["child", "read", &rig.outside.to_string_lossy()]);
    assert!(child_read.contains("DENIED read"), "{child_read}");
    assert!(
        !child_read.contains("secret outside the view"),
        "{child_read}"
    );
    let target = rig.workspace.join("written-by-the-child.txt");
    let child_put = rig.probe(&["child", "put", &target.to_string_lossy(), "child"]);
    assert!(child_put.contains("OK put"), "{child_put}");
    assert_eq!(std::fs::read_to_string(&target).expect("written"), "child");
}

#[test]
fn how_the_nul_device_answers_is_reported_for_the_record() {
    // Diagnostic evidence, not a verdict: the limitation above is stated for the one way a toolchain
    // opens NUL, and this prints every way this program can name it, so the record of a CI run shows
    // whether any other spelling is open.
    let rig = rig("nulvariants");
    let said = rig.probe(&["nulvariants"]);
    println!("{said}");
    assert!(said.starts_with("OK nulvariants"), "{said}");
    for name in ["NUL r=", "NUL w="] {
        assert!(said.contains(name), "{said}");
    }
}

#[test]
fn a_granted_network_reaches_what_the_host_can_reach() {
    // The only measurement of the internetClient capability: where the host itself can open a
    // connection to a public address, a container granted the network can too, and the same container
    // without the grant (tested above) cannot. Where the host has no route, there is nothing to compare.
    let address: std::net::SocketAddr = "1.1.1.1:443".parse().expect("address");
    if std::net::TcpStream::connect_timeout(&address, Duration::from_secs(5)).is_err() {
        eprintln!("skipped: this host cannot reach {address} itself");
        return;
    }
    let rig = rig("granted-reach");
    let outcome = rig.run_with(
        rig.policy().with_network(NetworkAccess::Allowed),
        &["connect", "1.1.1.1:443"],
    );
    assert!(
        outcome.stdout.text.starts_with("OK connect"),
        "{} {:?}",
        outcome.stdout.text,
        outcome.stderr.text
    );
    assert_eq!(outcome.isolation.level, IsolationLevel::Enforced);
}

#[test]
fn what_a_killed_host_left_granted_is_revoked_by_the_next_command() {
    use aporia_hardening::appcontainer::{Access, Container, grant};
    use aporia_sandbox::appcontainer::journal::Journal;
    let rig = rig("swept");
    let stale_dir = rig.temp.path().join("stale");
    std::fs::create_dir_all(&stale_dir).expect("stale dir");
    // A process that has ended, whose id stands for the host that died.
    let mut dead = std::process::Command::new(fixture())
        .args(["echo", "x"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("spawn");
    let dead_pid = dead.id();
    dead.wait().expect("wait");
    // What the dead host had done: a profile, a grant it never revoked, and its journal.
    let name = format!("aporia.stale.{dead_pid}");
    let container = Container::create(&name).expect("profile");
    let sid = container.sid().to_string();
    let mut journal = Journal::create(dead_pid, &name, &sid).expect("journal");
    journal.record(&stale_dir).expect("record");
    std::mem::forget(grant(&stale_dir, &sid, Access::ReadWrite).expect("grant"));
    std::mem::forget(container);
    std::mem::forget(journal);
    let listing = |path: &Path| {
        let out = std::process::Command::new("icacls")
            .arg(path)
            .output()
            .expect("icacls");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    assert!(
        listing(&stale_dir).contains("S-1-15-2-") || listing(&stale_dir).contains(&name),
        "the stale grant was not made: {}",
        listing(&stale_dir)
    );
    // Any later command sweeps it.
    let outcome = rig.run_with(rig.policy(), &["echo", "after"]);
    assert_eq!(outcome.stdout.text.trim(), "after", "{outcome:?}");
    let after = listing(&stale_dir);
    assert!(
        !after.contains("S-1-15-2-") && !after.contains(&name),
        "the dead host's access entry is still there: {after}"
    );
}
