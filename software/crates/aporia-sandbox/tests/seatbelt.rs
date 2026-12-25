//! The macOS view, attacked from inside by the fixture, on a real macOS kernel.
//!
//! Every assertion is on what the system said, and the last tests state what the profile does *not*
//! hide, so the claim in the documentation is exactly as wide as the evidence. On any other platform
//! the file compiles to nothing; the Linux view has its own tests in `isolation.rs`.
#![cfg(target_os = "macos")]

use aporia_sandbox::{
    ExecOutcome, ExecSpec, ExecStatus, IsolationLevel, IsolationPolicy, NetworkAccess,
    ProtectionState, ResourceLimits,
};
use std::path::{Path, PathBuf};

mod common;
use common::Temp;

fn fixture() -> &'static str {
    env!("CARGO_BIN_EXE_sandbox-fixture")
}

struct Rig {
    temp: Temp,
    workspace: PathBuf,
}

fn rig(tag: &str) -> Rig {
    let temp = Temp::new(tag);
    let workspace = temp.path().join("workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    std::fs::create_dir_all(temp.path().join("home")).expect("home");
    Rig { temp, workspace }
}

impl Rig {
    fn policy(&self) -> IsolationPolicy {
        let mut policy = IsolationPolicy::new(self.temp.path().join("scratch"))
            .expose_read_only(Path::new(fixture()))
            .expose_read_write(&self.workspace)
            .with_home(&self.temp.path().join("home"));
        for directory in aporia_sandbox::exposure::system_directories() {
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
                .with_timeout(30_000)
                .with_limits(
                    ResourceLimits {
                        cpu_seconds: Some(30),
                        open_files: Some(512),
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
            "{args:?}: {:?} {}",
            outcome.status,
            outcome.stderr.text
        );
        outcome.stdout.text.trim().to_string()
    }
}

#[test]
fn the_view_is_measured_by_a_probe_under_the_profile_and_reported_per_protection() {
    let rig = rig("measured");
    let outcome = rig.run_with(rig.policy(), &["echo", "inside"]);
    assert_eq!(
        outcome.stdout.text.trim(),
        "inside",
        "{:?} {}",
        outcome.status,
        outcome.stderr.text
    );
    let report = &outcome.isolation;
    assert_eq!(report.level, IsolationLevel::Enforced, "{report:?}");
    assert_eq!(report.fact("platform"), Some("macos"));
    for (key, expected) in [
        ("seatbelt_probe_read_outside", "denied"),
        ("seatbelt_probe_write_outside", "denied"),
        ("seatbelt_probe_list_home", "denied"),
        ("seatbelt_probe_workspace_write", "allowed"),
        ("seatbelt_probe_network", "denied"),
        ("seatbelt_probe_loopback", "denied"),
        ("seatbelt_probe_descriptors", "0"),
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
    assert_eq!(state("seatbelt_filesystem"), ProtectionState::Enforced);
    assert_eq!(state("seatbelt_network"), ProtectionState::Enforced);
    assert_eq!(state("rlimits"), ProtectionState::Enforced);
    // No PID namespace: said, not hidden.
    assert_eq!(state("process_tree_kill"), ProtectionState::Degraded);
}

#[test]
fn a_file_outside_every_exposure_cannot_be_read_written_or_listed() {
    let rig = rig("outside");
    let secret = rig.temp.path().join("secret.txt");
    std::fs::write(&secret, "host secret").expect("secret");
    let secret = secret.to_string_lossy().to_string();
    let read = rig.probe(&["read", &secret]);
    assert!(read.starts_with("DENIED read"), "{read}");
    assert!(!read.contains("host secret"));
    let put = rig.probe(&["put", &secret, "planted"]);
    assert!(put.starts_with("DENIED put"), "{put}");
    assert_eq!(
        std::fs::read_to_string(&secret).expect("read back"),
        "host secret"
    );
    let listing = rig.probe(&["list", &rig.temp.path().to_string_lossy()]);
    assert!(listing.starts_with("DENIED list"), "{listing}");
    // The control: the workspace is writable, and the write is the host's file.
    let inside = rig.workspace.join("made").to_string_lossy().to_string();
    assert!(rig.probe(&["put", &inside, "ok"]).starts_with("OK put"));
    assert_eq!(std::fs::read_to_string(&inside).expect("file"), "ok");
}

#[test]
fn the_network_is_refused_including_the_hosts_loopback_unless_it_was_granted() {
    let rig = rig("network");
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
    let address = listener.local_addr().expect("addr").to_string();
    let refused = rig.probe(&["connect", &address]);
    assert!(refused.starts_with("DENIED connect"), "{refused}");
    listener.set_nonblocking(true).expect("nonblocking");
    assert!(
        listener.accept().is_err(),
        "the command reached the host's loopback"
    );
    let own = rig.probe(&["loopback"]);
    assert!(own.starts_with("DENIED loopback"), "{own}");
    // A grant is the host's network, reported as degraded protection, and reachable.
    let granted = rig.run_with(
        rig.policy().with_network(NetworkAccess::Allowed),
        &["connect", &address],
    );
    assert!(
        granted.stdout.text.starts_with("OK connect"),
        "{}",
        granted.stdout.text
    );
    let network = granted
        .isolation
        .protections
        .iter()
        .find(|p| p.name == "seatbelt_network")
        .expect("network");
    assert_eq!(network.state, ProtectionState::Degraded);
}

/// A server on the host's loopback that echoes one connection, and the port it listens on.
fn echo_once() -> (u16, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("listener");
    let port = listener.local_addr().expect("address").port();
    let handle = std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buffer = [0_u8; 256];
            while let Ok(read) = stream.read(&mut buffer) {
                if read == 0 || stream.write_all(&buffer[..read]).is_err() {
                    break;
                }
            }
        }
    });
    (port, handle)
}

fn filtered(rig: &Rig, hosts: &[&str], private: bool) -> IsolationPolicy {
    let mut filter = aporia_sandbox::NetworkFilter::parse(hosts).expect("rules");
    if private {
        filter = filter.with_private_addresses();
    }
    rig.policy().with_network_filter(filter)
}

#[test]
fn a_filtered_view_reaches_a_listed_host_through_the_proxy_port_and_nothing_else() {
    let rig = rig("filter-allowed");
    let (port, server) = echo_once();
    let target = format!("127.0.0.1:{port}");
    let outcome = rig.run_with(
        filtered(&rig, &[&target], true),
        &["viaproxy", &target, "hello"],
    );
    assert_eq!(
        outcome.stdout.text.trim(),
        "OK viaproxy HTTP/1.1 200 Connection established | hello",
        "status {:?}; stderr: {}; {}",
        outcome.status,
        outcome.stderr.text,
        outcome.isolation.describe()
    );
    server.join().expect("server");
    let report = &outcome.isolation;
    assert_eq!(
        report.level,
        IsolationLevel::Enforced,
        "{}",
        report.describe()
    );
    assert_eq!(report.fact("net_filter_allowed"), Some("1"));
    assert_eq!(report.fact("seatbelt_probe_proxy"), Some("reachable"));
    assert_eq!(report.fact("seatbelt_probe_loopback"), Some("denied"));
    assert!(
        report.describe().contains("network filtered to"),
        "{}",
        report.describe()
    );
    let network = report
        .protections
        .iter()
        .find(|p| p.name == "seatbelt_network")
        .expect("network");
    assert_eq!(
        network.state,
        ProtectionState::Enforced,
        "{}",
        network.detail
    );
}

#[test]
fn a_filtered_view_refuses_an_unlisted_host_and_cannot_reach_the_hosts_own_listeners_directly() {
    let rig = rig("filter-denied");
    let refused = rig.run_with(
        filtered(&rig, &["crates.io"], false),
        &["viaproxy", "example.org:443"],
    );
    assert_eq!(
        refused.stdout.text.trim(),
        "OK viaproxy HTTP/1.1 403 Forbidden",
        "stderr: {}",
        refused.stderr.text
    );
    assert_eq!(
        refused.isolation.fact("net_filter_denied_hosts"),
        Some("example.org:443")
    );
    // The host's own listener, directly, is not the proxy's port and is refused by the profile.
    let (port, server) = echo_once();
    let target = format!("127.0.0.1:{port}");
    let direct = rig.run_with(filtered(&rig, &[&target], true), &["connect", &target]);
    assert!(
        direct.stdout.text.starts_with("DENIED connect"),
        "{}",
        direct.stdout.text
    );
    let _ = std::net::TcpStream::connect(&target);
    server.join().expect("server");
}

#[test]
fn a_descriptor_the_host_left_open_does_not_reach_the_command() {
    let rig = rig("inherited-fd");
    let secret = rig.temp.path().join("secret-outside-the-view");
    std::fs::write(&secret, "host secret").expect("secret");
    let file = std::fs::File::open(&secret).expect("open");
    rustix::io::fcntl_setfd(&file, rustix::io::FdFlags::empty()).expect("clear close-on-exec");
    // The fixture's `fds` probe lists /proc on Linux; here the launcher's own count is the measure.
    let outcome = rig.run_with(rig.policy(), &["echo", "x"]);
    drop(file);
    assert_eq!(
        outcome.isolation.fact("seatbelt_probe_descriptors"),
        Some("0")
    );
}

#[test]
fn what_the_profile_does_not_hide_is_stated_in_the_report() {
    let rig = rig("limits");
    let outcome = rig.run_with(rig.policy(), &["echo", "x"]);
    let gaps = outcome.isolation.not_enforced.join("\n");
    for needle in [
        "deprecated",
        "no PID namespace",
        "no system-call filter",
        "per process",
    ] {
        assert!(
            gaps.contains(needle),
            "the report does not say `{needle}`:\n{gaps}"
        );
    }
}

#[test]
fn a_program_that_does_not_exist_did_not_run() {
    let rig = rig("absent");
    let outcome = aporia_sandbox::exec_in(
        &rig.workspace,
        &ExecSpec::new(vec!["no-such-program".to_string()])
            .with_isolation(rig.policy(), Path::new(fixture())),
    );
    let ExecStatus::LaunchFailed(reason) = &outcome.status else {
        panic!("{outcome:?}");
    };
    assert!(reason.contains("no-such-program"), "{reason}");
}

#[test]
fn a_view_that_cannot_be_built_refuses_the_command_unless_degradation_was_allowed() {
    let rig = rig("refuse");
    // A working directory outside every exposure is refused before anything runs.
    let outcome = aporia_sandbox::exec_in(
        &std::env::temp_dir(),
        &ExecSpec::new(vec![
            fixture().to_string(),
            "echo".to_string(),
            "x".to_string(),
        ])
        .with_isolation(rig.policy(), Path::new(fixture())),
    );
    assert!(outcome.stdout.text.is_empty(), "{}", outcome.stdout.text);
    assert_eq!(outcome.isolation.level, IsolationLevel::Refused);
}
