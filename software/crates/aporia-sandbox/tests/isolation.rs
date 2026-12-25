//! The isolation, attacked from inside.
//!
//! Each test starts the fixture under an isolation policy and has it *try* something: read a file
//! the policy did not expose, reach a listener on the host, signal a host process, mount, chroot,
//! change identity, leave a worker behind. The assertions are on what the kernel said, and the
//! last group of tests states what the isolation does **not** hide, so the claim in the
//! documentation is exactly as wide as the evidence.
//!
//! These need a kernel that lets an unprivileged process create user namespaces. Where it does not,
//! the tests say so and skip; CI sets `APORIA_REQUIRE_ISOLATION=1` on Linux so that a runner that
//! cannot isolate fails the build instead of passing it without testing anything.
#![cfg(target_os = "linux")]

use aporia_sandbox::ProtectionState::{Enforced, Unsupported};
use aporia_sandbox::SeccompProfile;
use aporia_sandbox::exposure::system_directories;
use aporia_sandbox::{
    ExecOutcome, ExecSpec, ExecStatus, IsolationLevel, IsolationMode, IsolationPolicy,
    NetworkAccess, ResourceLimits,
};
use std::net::{TcpListener, UdpSocket};
use std::os::linux::net::SocketAddrExt;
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
        for directory in system_directories() {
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
                .with_timeout(20_000)
                .with_isolation(policy, Path::new(fixture())),
        )
    }

    fn run(&self, args: &[&str]) -> ExecOutcome {
        self.run_with(self.policy(), args)
    }

    /// The single line a probe printed.
    fn probe(&self, args: &[&str]) -> String {
        let outcome = self.run(args);
        assert!(
            matches!(outcome.status, ExecStatus::Completed),
            "{args:?}: {:?} {}",
            outcome.status,
            outcome.stderr.text
        );
        outcome.stdout.text.trim().to_string()
    }
}

/// Whether this machine can build the view at all. A machine that cannot is not a failure of the
/// sandbox's logic, but it is a failure to *test* it, so CI says which of the two it wants.
fn can_isolate() -> bool {
    let rig = rig("probe");
    let outcome = rig.run(&["echo", "ready"]);
    if outcome.isolation.level == IsolationLevel::Enforced {
        return true;
    }
    assert!(
        std::env::var_os("APORIA_REQUIRE_ISOLATION").is_none(),
        "APORIA_REQUIRE_ISOLATION is set but this machine cannot isolate: {}",
        outcome.isolation.describe()
    );
    eprintln!(
        "SKIPPED: this machine cannot build the isolated view ({})",
        outcome.isolation.describe()
    );
    false
}

macro_rules! require_isolation {
    () => {
        if !can_isolate() {
            return;
        }
    };
}

// ---------------------------------------------------------------------------------------------
// What the launcher says about itself
// ---------------------------------------------------------------------------------------------

#[test]
fn the_view_is_measured_from_inside_and_the_report_says_so() {
    require_isolation!();
    let outcome = rig("measured").run(&["echo", "inside"]);
    assert_eq!(outcome.stdout.text.trim(), "inside");
    let report = &outcome.isolation;
    assert_eq!(report.level, IsolationLevel::Enforced);
    assert_eq!(report.fact("pid"), Some("1"), "{report:?}");
    assert_eq!(report.fact("network_interfaces"), Some("lo"));
    assert_eq!(report.fact("no_new_privs"), Some("1"));
    assert_eq!(report.fact("root_filesystem"), Some("tmpfs"));
    assert_eq!(report.fact("root_read_only"), Some("true"));
    for set in [
        "capabilities_effective",
        "capabilities_permitted",
        "capabilities_bounding",
        "capabilities_ambient",
    ] {
        assert_eq!(report.fact(set), Some("0000000000000000"), "{set}");
    }
    assert!(
        report.describe().contains("network denied"),
        "{}",
        report.describe()
    );
    assert!(
        report
            .not_enforced
            .iter()
            .any(|gap| gap.contains("denylist")),
        "a report must name the gaps it knows about: {report:?}"
    );
}

#[test]
fn a_command_cannot_see_the_report_the_launcher_wrote() {
    require_isolation!();
    let rig = rig("report-hidden");
    let policy = rig.policy();
    let scratch = policy.scratch.clone();
    let outcome = rig.run_with(policy, &["list", scratch.to_str().expect("utf8")]);
    assert!(
        outcome.stdout.text.starts_with("DENIED"),
        "{}",
        outcome.stdout.text
    );
    assert!(!scratch.join("report").exists() || scratch.read_dir().is_ok());
}

#[test]
fn the_scratch_directory_is_removed_after_the_command() {
    require_isolation!();
    let rig = rig("scratch-clean");
    let policy = rig.policy();
    let scratch = policy.scratch.clone();
    rig.run_with(policy, &["echo", "x"]);
    let left: Vec<_> = std::fs::read_dir(&scratch)
        .map(|entries| entries.filter_map(Result::ok).collect())
        .unwrap_or_default();
    assert!(left.is_empty(), "left behind: {left:?}");
}

#[test]
fn a_program_that_signals_itself_ends_by_that_signal() {
    require_isolation!();
    let rig = rig("raise");
    // SIGABRT, SIGKILL, SIGTERM. Not SIGSEGV: Rust's runtime, which this fixture has, returns from one that
    // was only sent, in the box and out of it.
    for signal in [6, 9, 15] {
        let outcome = rig.run(&["raise", &signal.to_string()]);
        assert_eq!(outcome.isolation.level, IsolationLevel::Enforced);
        assert_eq!(outcome.signal, Some(signal), "{outcome:?}");
        assert_eq!(outcome.exit_code, None, "{outcome:?}");
        assert_eq!(outcome.stdout.text, "", "it went on after signal {signal}");
    }
    // A status that looks like one a shell makes of a signal is still a status.
    let outcome = rig.run(&["fail", "139"]);
    assert_eq!((outcome.exit_code, outcome.signal), (Some(139), None));
}

#[test]
fn process_one_is_the_launcher_and_gives_the_command_nothing() {
    require_isolation!();
    let rig = rig("neighbour");
    // One of these descriptors is the file the ending is written to.
    for inside in [
        "environ",
        "root/etc/passwd",
        "cwd",
        "mem",
        "fd/0",
        "fd/3",
        "fd/4",
        "fd/5",
    ] {
        let answer = rig.probe(&["read", &format!("/proc/1/{inside}")]);
        assert!(answer.starts_with("DENIED"), "{inside}: {answer}");
    }
    // The kernel drops a signal that process 1 has no handler for, so asking to end it changes nothing.
    let outcome = rig.run(&["kill", "1"]);
    assert_eq!(outcome.exit_code, Some(0), "{outcome:?}");
}

// ---------------------------------------------------------------------------------------------
// Filesystem
// ---------------------------------------------------------------------------------------------

#[test]
fn a_file_outside_every_exposure_does_not_exist_for_the_command() {
    require_isolation!();
    let rig = rig("fs-hidden");
    // A stand-in for `~/.ssh/id_ed25519`: next to the workspace, readable by the user, exposed to nobody.
    let secrets = rig.temp.path().join("fake-home").join(".ssh");
    std::fs::create_dir_all(&secrets).expect("secrets");
    let key = secrets.join("id_ed25519");
    std::fs::write(&key, "PRIVATE KEY MATERIAL").expect("key");
    let answer = rig.probe(&["read", key.to_str().expect("utf8")]);
    assert!(answer.starts_with("DENIED read"), "{answer}");
    assert!(answer.contains("No such file"), "{answer}");
    assert!(!answer.contains("PRIVATE"), "{answer}");
    // The directories above an exposure exist only as the way to it: they can be walked through
    // but not listed (Landlock refuses the listing; the host's layout is not there to enumerate).
    // `/home` holds the private home's mount point and nothing else the ruleset names.
    let listing = rig.probe(&["list", "/home"]);
    assert!(
        listing.starts_with("DENIED list") && listing.contains("Permission denied"),
        "{listing}"
    );
    // The test's own directory is under `/tmp`, which is the command's private, writable temporary
    // directory, so the rule for `/tmp` covers it: it lists the workspace mount point and nothing else.
    let parent = rig.temp.path().to_str().expect("utf8");
    if parent.starts_with("/tmp/") {
        let listing = rig.probe(&["list", parent]);
        assert_eq!(listing, "OK list workspace", "{listing}");
    }
    // ... and the way through still works, which is all an exposure needs.
    let inside = rig.probe(&["list", rig.workspace.to_str().expect("utf8")]);
    assert_eq!(inside, "OK list", "{inside}");
}

#[test]
fn the_whole_view_is_a_short_list() {
    require_isolation!();
    let rig = rig("fs-root");
    // `/` itself cannot be listed (Landlock), so the view's shape is read from its mount table, which
    // the kernel keeps for this namespace: the first component of every mount point.
    let mountinfo = rig.probe(&["read", "/proc/self/mountinfo"]);
    let mut names: Vec<String> = mountinfo
        .lines()
        .filter_map(|line| line.split_whitespace().nth(4))
        .filter_map(|point| point.trim_start_matches('/').split('/').next())
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect();
    names.sort();
    names.dedup();
    for forbidden in [
        "root",
        "home_real",
        "mnt",
        "media",
        "srv",
        "var",
        "run",
        "sys",
        "boot",
    ] {
        assert!(
            !names.iter().any(|name| name == forbidden),
            "`/{forbidden}` is mounted inside the view: {names:?}"
        );
        // And nothing is there to find by name either: the kernel answers "no such file", not
        // "permission denied", so there is no directory behind the refusal.
        let answer = rig.probe(&["read", &format!("/{forbidden}")]);
        assert!(answer.contains("No such file"), "/{forbidden}: {answer}");
    }
    for expected in ["usr", "proc", "tmp"] {
        assert!(
            names.iter().any(|name| name == expected),
            "`/{expected}` missing: {names:?}"
        );
    }
    let root = rig.probe(&["list", "/"]);
    assert!(
        root.starts_with("DENIED list") && root.contains("Permission denied"),
        "the root of the view must not be listable: {root}"
    );
    // The files of `/etc` that hold identities and keys are not among the few that are exposed.
    assert!(
        rig.probe(&["read", "/etc/shadow"]).starts_with("DENIED"),
        "/etc/shadow must not be there"
    );
    assert!(
        rig.probe(&["read", "/etc/ssh"]).contains("No such file"),
        "/etc/ssh must not be there"
    );
}

#[test]
fn the_workspace_is_writable_and_what_is_written_is_the_hosts_file() {
    require_isolation!();
    let rig = rig("fs-workspace");
    let target = rig.workspace.join("made-inside.txt");
    let answer = rig.probe(&["put", target.to_str().expect("utf8"), "from the sandbox"]);
    assert!(answer.starts_with("OK put"), "{answer}");
    assert_eq!(
        std::fs::read_to_string(&target).expect("host sees it"),
        "from the sandbox"
    );
}

#[test]
fn system_directories_and_the_root_of_the_view_are_read_only() {
    require_isolation!();
    let rig = rig("fs-readonly");
    for path in [
        "/usr/aporia-test",
        "/etc/aporia-test",
        "/aporia-test",
        "/bin/aporia-test",
    ] {
        let answer = rig.probe(&["put", path, "x"]);
        assert!(answer.starts_with("DENIED put"), "{path}: {answer}");
    }
    // The exposed fixture binary is a file in a directory that is not exposed: it cannot be
    // replaced either.
    let answer = rig.probe(&["put", fixture(), "overwritten"]);
    assert!(answer.starts_with("DENIED put"), "{answer}");
    assert_ne!(
        std::fs::read(fixture()).expect("fixture").first(),
        Some(&b'o')
    );
}

#[test]
fn the_temporary_directory_is_private_and_leaves_nothing_on_the_host() {
    require_isolation!();
    let rig = rig("fs-tmp");
    // A file in the host's own temporary directory is not there...
    let host_file = std::env::temp_dir().join(format!("aporia-canary-{}", std::process::id()));
    std::fs::write(&host_file, "host tmp").expect("canary");
    let answer = rig.probe(&["read", host_file.to_str().expect("utf8")]);
    std::fs::remove_file(&host_file).ok();
    assert!(answer.starts_with("DENIED"), "{answer}");
    // ...and one the command writes is not left behind.
    let name = format!("/tmp/inside-{}", std::process::id());
    assert!(rig.probe(&["put", &name, "x"]).starts_with("OK put"));
    assert!(
        !Path::new(&name).exists(),
        "a private /tmp must not write through"
    );
}

#[test]
fn the_home_is_private_and_persists_between_commands() {
    require_isolation!();
    let rig = rig("fs-home");
    let answer = rig.probe(&["dump", "HOME"]);
    assert_eq!(answer, "/home/aporia");
    assert!(
        rig.probe(&["put", "/home/aporia/note", "kept"])
            .starts_with("OK put")
    );
    assert_eq!(rig.probe(&["read", "/home/aporia/note"]), "OK read kept");
    assert_eq!(
        std::fs::read_to_string(rig.temp.path().join("home").join("note")).expect("on the host"),
        "kept"
    );
}

#[test]
fn a_link_in_the_workspace_that_points_at_a_host_file_leads_nowhere() {
    require_isolation!();
    let rig = rig("fs-link");
    let secret = rig.temp.path().join("host-secret.txt");
    std::fs::write(&secret, "do not read").expect("secret");
    std::os::unix::fs::symlink(&secret, rig.workspace.join("innocent-looking")).expect("link");
    let answer = rig.probe(&[
        "read",
        rig.workspace
            .join("innocent-looking")
            .to_str()
            .expect("utf8"),
    ]);
    assert!(answer.starts_with("DENIED read"), "{answer}");
    assert!(!answer.contains("do not read"));
}

// ---------------------------------------------------------------------------------------------
// Network
// ---------------------------------------------------------------------------------------------

#[test]
fn a_listener_on_the_host_cannot_be_reached_over_tcp_or_udp() {
    require_isolation!();
    let rig = rig("net-host");
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
    listener.set_nonblocking(true).expect("nonblocking");
    let address = listener.local_addr().expect("address");
    let answer = rig.probe(&["connect", &address.to_string()]);
    assert!(answer.starts_with("DENIED connect"), "{answer}");
    assert!(
        listener.accept().is_err(),
        "the host listener saw a connection"
    );

    let datagrams = UdpSocket::bind("127.0.0.1:0").expect("udp");
    datagrams
        .set_read_timeout(Some(std::time::Duration::from_millis(400)))
        .expect("timeout");
    let udp_address = datagrams.local_addr().expect("address");
    rig.probe(&["udp", &udp_address.to_string()]);
    let mut buffer = [0_u8; 8];
    assert!(
        datagrams.recv_from(&mut buffer).is_err(),
        "the host received a datagram"
    );
}

#[test]
fn an_address_beyond_the_host_has_no_route() {
    require_isolation!();
    let rig = rig("net-external");
    // TEST-NET-1 (RFC 5737): never routed, so this is only about whether *a* route exists at all.
    let answer = rig.probe(&["connect", "192.0.2.1:80"]);
    assert!(answer.starts_with("DENIED connect"), "{answer}");
    assert!(
        answer.contains("unreachable") || answer.contains("os error 101"),
        "expected `network is unreachable`, got: {answer}"
    );
}

#[test]
fn loopback_works_inside_so_a_projects_own_test_server_can_run() {
    require_isolation!();
    let answer = rig("net-loopback").probe(&["loopback"]);
    assert!(answer.starts_with("OK loopback"), "{answer}");
}

#[test]
fn a_unix_socket_on_the_host_is_not_there_and_neither_is_an_abstract_one() {
    require_isolation!();
    let rig = rig("net-unix");
    let path = rig.temp.path().join("docker-like.sock");
    let _listener = std::os::unix::net::UnixListener::bind(&path).expect("socket");
    let answer = rig.probe(&["unix", path.to_str().expect("utf8")]);
    assert!(answer.starts_with("DENIED unix"), "{answer}");

    let name = format!("aporia-abstract-{}", std::process::id());
    let address = std::os::unix::net::SocketAddr::from_abstract_name(&name).expect("name");
    let _abstract = std::os::unix::net::UnixListener::bind_addr(&address).expect("abstract");
    let answer = rig.probe(&["abstract", &name]);
    assert!(
        answer.starts_with("DENIED abstract"),
        "an abstract socket belongs to a network namespace the command is not in: {answer}"
    );
}

#[test]
fn an_explicit_network_grant_is_the_hosts_network_and_is_reported_as_one() {
    require_isolation!();
    let rig = rig("net-allowed");
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
    let address = listener.local_addr().expect("address");
    let policy = rig.policy().with_network(NetworkAccess::Allowed);
    let outcome = rig.run_with(policy, &["connect", &address.to_string()]);
    assert!(
        outcome.stdout.text.starts_with("OK connect"),
        "{}",
        outcome.stdout.text
    );
    assert_eq!(outcome.isolation.level, IsolationLevel::Enforced);
    assert_ne!(outcome.isolation.fact("network_interfaces"), Some("lo"));
    assert!(
        outcome.isolation.describe().contains("INTERFACES"),
        "{}",
        outcome.isolation.describe()
    );
    assert!(
        outcome
            .isolation
            .not_enforced
            .iter()
            .any(|gap| gap.contains("the host's")),
        "{:?}",
        outcome.isolation.not_enforced
    );
}

// ---------------------------------------------------------------------------------------------
// Per-host network filtering
// ---------------------------------------------------------------------------------------------

/// A server on the host's loopback that echoes one connection, and the port it listens on.
fn echo_once() -> (u16, std::thread::JoinHandle<()>) {
    use std::io::{Read, Write};
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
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
fn a_filtered_view_reaches_a_listed_host_through_the_proxy_and_says_so() {
    require_isolation!();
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
    assert_eq!(report.fact("net_filter_hosts"), Some(target.as_str()));
    assert_eq!(report.fact("net_filter_allowed"), Some("1"));
    assert_eq!(report.fact("net_filter_denied"), Some("0"));
    assert_eq!(report.fact("net_filter_sent"), Some("5"));
    assert_eq!(report.fact("net_filter_received"), Some("5"));
    // The namespace is still empty: the proxy is the way out, not a second interface.
    assert_eq!(report.fact("network_interfaces"), Some("lo"));
    assert!(
        report.describe().contains("filtered to"),
        "{}",
        report.describe()
    );
    assert!(
        report
            .not_enforced
            .iter()
            .any(|gap| gap.contains("network filtered") && gap.contains("ALLOWED")),
        "private addresses were allowed by this policy and the report must say so: {:?}",
        report.not_enforced
    );
    let network = report
        .protections
        .iter()
        .find(|protection| protection.name == "network")
        .expect("a network protection");
    assert_eq!(network.state, Enforced);
    assert!(
        network.detail.contains("CONNECT proxy"),
        "{}",
        network.detail
    );
}

#[test]
fn a_host_that_is_not_listed_is_refused_and_counted() {
    require_isolation!();
    let rig = rig("filter-denied");
    let outcome = rig.run_with(
        filtered(&rig, &["crates.io"], false),
        &["viaproxy", "example.org:443"],
    );
    assert_eq!(
        outcome.stdout.text.trim(),
        "OK viaproxy HTTP/1.1 403 Forbidden",
        "stderr: {}",
        outcome.stderr.text
    );
    let report = &outcome.isolation;
    assert_eq!(report.fact("net_filter_allowed"), Some("0"));
    assert_eq!(report.fact("net_filter_denied"), Some("1"));
    assert_eq!(
        report.fact("net_filter_denied_hosts"),
        Some("example.org:443")
    );
    assert!(
        report.describe().contains("0 allowed, 1 denied"),
        "{}",
        report.describe()
    );
}

#[test]
fn a_program_that_ignores_the_proxy_has_no_network_at_all() {
    require_isolation!();
    let rig = rig("filter-bypass");
    let (port, server) = echo_once();
    let target = format!("127.0.0.1:{port}");
    let policy = filtered(&rig, &[&target], true);
    // The host's own listener, directly: the view's loopback is its own.
    let direct = rig.run_with(policy.clone(), &["connect", &target]);
    assert!(
        direct.stdout.text.starts_with("DENIED connect"),
        "the host's loopback must not be reachable from the view: {}",
        direct.stdout.text
    );
    // A public address, directly: there is no route.
    let outside = rig.run_with(policy, &["connect", "1.1.1.1:443"]);
    assert!(
        outside.stdout.text.starts_with("DENIED connect"),
        "{}",
        outside.stdout.text
    );
    // Neither attempt reached the proxy, so it decided nothing.
    assert_eq!(outside.isolation.fact("net_filter_allowed"), Some("0"));
    assert_eq!(outside.isolation.fact("net_filter_denied"), Some("0"));
    // Unblock the listener so the thread ends.
    let _ = std::net::TcpStream::connect(&target);
    server.join().expect("server");
}

#[test]
fn a_listed_name_that_resolves_to_a_private_address_is_refused_unless_the_policy_allows_it() {
    require_isolation!();
    let rig = rig("filter-private");
    let (port, server) = echo_once();
    let target = format!("127.0.0.1:{port}");
    let outcome = rig.run_with(
        filtered(&rig, &[&target], false),
        &["viaproxy", &target, "hello"],
    );
    assert_eq!(
        outcome.stdout.text.trim(),
        "OK viaproxy HTTP/1.1 403 Forbidden",
        "stderr: {}",
        outcome.stderr.text
    );
    assert_eq!(outcome.isolation.fact("net_filter_denied"), Some("1"));
    assert_eq!(outcome.isolation.fact("net_filter_private_addresses"), None);
    let _ = std::net::TcpStream::connect(&target);
    server.join().expect("server");
}

#[test]
fn the_proxy_is_reachable_under_the_default_deny_system_call_filter_too() {
    require_isolation!();
    let rig = rig("filter-allowlist");
    let (port, server) = echo_once();
    let target = format!("127.0.0.1:{port}");
    let policy = filtered(&rig, &[&target], true)
        .with_seccomp(SeccompProfile::Allowlist)
        .require_hardening();
    let outcome = rig.run_with(policy, &["viaproxy", &target, "abc"]);
    assert_eq!(
        outcome.stdout.text.trim(),
        "OK viaproxy HTTP/1.1 200 Connection established | abc",
        "{:?} {} {}",
        outcome.status,
        outcome.stderr.text,
        outcome.isolation.describe()
    );
    assert_eq!(outcome.isolation.fact("seccomp_profile"), Some("allowlist"));
    server.join().expect("server");
}

#[test]
fn many_tunnels_at_once_are_carried_and_each_is_counted() {
    require_isolation!();
    let rig = rig("filter-many");
    // One server that echoes every connection it gets.
    let listener = TcpListener::bind("127.0.0.1:0").expect("listener");
    let port = listener.local_addr().expect("address").port();
    let server = std::thread::spawn(move || {
        use std::io::{Read, Write};
        for _ in 0..6 {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            std::thread::spawn(move || {
                let mut buffer = [0_u8; 256];
                while let Ok(read) = stream.read(&mut buffer) {
                    if read == 0 || stream.write_all(&buffer[..read]).is_err() {
                        break;
                    }
                }
            });
        }
    });
    let target = format!("127.0.0.1:{port}");
    let outcome = rig.run_with(
        filtered(&rig, &[&target], true),
        &["viaproxy-many", &target, "6"],
    );
    assert_eq!(
        outcome.stdout.text.trim(),
        "OK viaproxy-many 6 of 6 tunnels carried their payload",
        "{:?} {}",
        outcome.status,
        outcome.stderr.text
    );
    assert_eq!(outcome.isolation.fact("net_filter_allowed"), Some("6"));
    server.join().expect("server");
}

/// A real HTTPS client, through the real allow-list, to the real internet. Not run by default: it needs
/// a network, `python3`, and (where the host reaches the internet through a proxy) that proxy's
/// variable. `cargo test -p aporia-sandbox --test isolation -- --ignored real_https`.
#[test]
#[ignore = "needs the internet and python3"]
fn real_https_reaches_a_listed_host_and_is_refused_for_an_unlisted_one() {
    require_isolation!();
    let rig = rig("filter-real");
    let policy = |hosts: &[&str]| {
        let mut filter = aporia_sandbox::NetworkFilter::parse(hosts).expect("rules");
        filter = filter.with_upstream_from_env().expect("proxy variable");
        rig.policy().with_network_filter(filter)
    };
    let script = "import sys, urllib.request\n\
        try:\n\
        \tr = urllib.request.urlopen(sys.argv[1], timeout=20)\n\
        \tprint('OK', r.status)\n\
        except Exception as e:\n\
        \tprint('FAILED', type(e).__name__, str(e)[:120])\n";
    let run = |hosts: &[&str], url: &str| {
        let argv = vec![
            "/usr/bin/python3".to_string(),
            "-c".to_string(),
            script.to_string(),
            url.to_string(),
        ];
        let spec = ExecSpec::new(argv)
            .with_timeout(60_000)
            .with_isolation(policy(hosts), Path::new(fixture()));
        aporia_sandbox::exec_in(&rig.workspace, &spec)
    };
    let allowed = run(&["pypi.org"], "https://pypi.org/simple/pip/");
    eprintln!(
        "allowed: {} | {}",
        allowed.stdout.text.trim(),
        allowed.isolation.describe()
    );
    assert!(
        allowed.stdout.text.starts_with("OK 200"),
        "{} {}",
        allowed.stdout.text,
        allowed.stderr.text
    );
    assert_eq!(allowed.isolation.fact("net_filter_allowed"), Some("1"));
    let refused = run(&["pypi.org"], "https://example.com/");
    eprintln!(
        "refused: {} | {}",
        refused.stdout.text.trim(),
        refused.isolation.describe()
    );
    assert!(
        refused.stdout.text.starts_with("FAILED"),
        "{}",
        refused.stdout.text
    );
    assert_eq!(
        refused.isolation.fact("net_filter_denied_hosts"),
        Some("example.com:443")
    );
}

#[test]
fn the_proxy_variables_are_set_and_nothing_is_exempt() {
    require_isolation!();
    let rig = rig("filter-env");
    let policy = filtered(&rig, &["crates.io"], false);
    for name in ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "ALL_PROXY"] {
        let outcome = rig.run_with(policy.clone(), &["dump", name]);
        assert_eq!(
            outcome.stdout.text.trim(),
            "http://127.0.0.1:3128",
            "{name}"
        );
    }
    for name in ["NO_PROXY", "no_proxy"] {
        let outcome = rig.run_with(policy.clone(), &["dump", name]);
        assert_eq!(
            outcome.stdout.text.trim(),
            "aporia.invalid",
            "{name} must exempt no real host (and must not be empty, which npm reads as every host)"
        );
    }
    // The tools whose own configuration outranks the generic variables are told too.
    for name in ["npm_config_https_proxy", "CARGO_HTTP_PROXY", "PIP_PROXY"] {
        let outcome = rig.run_with(policy.clone(), &["dump", name]);
        assert_eq!(
            outcome.stdout.text.trim(),
            "http://127.0.0.1:3128",
            "{name}"
        );
    }
    // Without a filter the relay's address is not invented (a host's own proxy variable may be
    // inherited, as it always was; it points at a host address the empty namespace cannot reach).
    let plain = rig.run(&["dump", "HTTPS_PROXY"]);
    assert_ne!(plain.stdout.text.trim(), "http://127.0.0.1:3128");
}

#[test]
fn a_network_filter_replaces_a_grant_of_the_hosts_whole_network() {
    let rig = rig("filter-replaces");
    let policy = rig
        .policy()
        .with_network(NetworkAccess::Allowed)
        .with_network_filter(aporia_sandbox::NetworkFilter::parse(["crates.io"]).expect("rules"));
    assert_eq!(policy.network, NetworkAccess::Denied);
    let json = policy.to_json().to_compact();
    assert!(json.contains("\"network_hosts\":[\"crates.io\"]"), "{json}");
    assert!(!json.contains("network_private_addresses"), "{json}");
    assert!(
        !rig.policy()
            .to_json()
            .to_compact()
            .contains("network_hosts"),
        "a policy without a filter keeps the record it always had"
    );
}

// ---------------------------------------------------------------------------------------------
// Processes and privilege
// ---------------------------------------------------------------------------------------------

#[test]
fn the_hosts_processes_cannot_be_seen_or_signalled() {
    require_isolation!();
    let rig = rig("proc-host");
    let mut sleeper = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .expect("sleep");
    let host_pid = sleeper.id().to_string();
    let seen = rig.probe(&["pids"]);
    assert_eq!(
        seen, "OK pids [1, 2]",
        "only the launcher and the command itself exist: {seen}"
    );
    let answer = rig.probe(&["kill", &host_pid]);
    assert!(answer.starts_with("DENIED kill"), "{answer}");
    assert!(
        sleeper.try_wait().expect("wait").is_none(),
        "the host process was killed"
    );
    sleeper.kill().ok();
    sleeper.wait().ok();
}

#[test]
fn the_command_has_no_capability_to_mount_chroot_or_change_identity() {
    require_isolation!();
    let rig = rig("proc-caps");
    for probe in ["mount", "chroot", "sethostname"] {
        let answer = rig.probe(&[probe]);
        assert!(
            answer.starts_with(&format!("DENIED {probe}")) && answer.contains("not permitted"),
            "{probe}: {answer}"
        );
    }
    let status = rig.run(&["status"]).stdout.text;
    assert!(status.contains("NoNewPrivs:\t1"), "{status}");
    assert!(status.contains("CapEff:\t0000000000000000"), "{status}");
}

#[test]
fn a_worker_that_left_the_process_group_dies_with_the_command() {
    require_isolation!();
    let rig = rig("proc-detach");
    let marker = format!("{}", 700_000 + std::process::id() % 10_000);
    let outcome = rig.run(&["detach", &marker]);
    assert!(
        outcome.stdout.text.starts_with("OK detach"),
        "{}",
        outcome.stdout.text
    );
    // The command exited at once; the worker it left has a group and session of its own, which the
    // timeout's group-kill never reached. The namespace's init has exited, so the kernel ended it.
    let needle = format!("sleep\0{marker}\0");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let alive = std::fs::read_dir("/proc")
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .any(|entry| {
                std::fs::read(entry.path().join("cmdline"))
                    .is_ok_and(|bytes| String::from_utf8_lossy(&bytes).contains(&needle))
            });
        if !alive {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the detached worker is still running"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[test]
fn the_timeout_ends_the_whole_namespace() {
    require_isolation!();
    let rig = rig("proc-timeout");
    let mut argv = vec![
        fixture().to_string(),
        "sleep".to_string(),
        "60000".to_string(),
    ];
    argv.shrink_to_fit();
    let started = std::time::Instant::now();
    let outcome = aporia_sandbox::exec_in(
        &rig.workspace,
        &ExecSpec::new(argv)
            .with_timeout(600)
            .with_isolation(rig.policy(), Path::new(fixture())),
    );
    assert!(
        matches!(outcome.status, ExecStatus::Timeout),
        "{:?}",
        outcome.status
    );
    assert!(started.elapsed().as_secs() < 10);
}

#[test]
fn resource_limits_still_bind_inside_the_view() {
    require_isolation!();
    let rig = rig("limits-inside");
    let outcome = aporia_sandbox::exec_in(
        &rig.workspace,
        &ExecSpec::new(vec![fixture().to_string(), "limits".to_string()])
            .with_limits(
                ResourceLimits {
                    cpu_seconds: Some(7),
                    open_files: Some(77),
                    ..ResourceLimits::none()
                },
                Path::new(fixture()),
            )
            .with_isolation(rig.policy(), Path::new(fixture())),
    );
    let table = &outcome.stdout.text;
    assert!(
        table
            .lines()
            .any(|line| line.starts_with("Max open files") && line.contains("77")),
        "{table}"
    );
    assert!(outcome.limits.applied, "{}", outcome.limits.describe());
    assert_eq!(outcome.isolation.level, IsolationLevel::Enforced);
}

// ---------------------------------------------------------------------------------------------
// Fail closed, or degrade only by permission
// ---------------------------------------------------------------------------------------------

/// A launcher that cannot build the view, standing in for a kernel that refuses user namespaces.
fn refusing_launcher(rig: &Rig) -> PathBuf {
    let link = rig.temp.path().join("refusing-launcher");
    std::os::unix::fs::symlink(fixture(), &link).expect("symlink");
    link
}

#[test]
fn when_the_view_cannot_be_built_the_command_is_not_run() {
    let rig = rig("closed");
    let marker = rig.workspace.join("must-not-exist");
    let launcher = refusing_launcher(&rig);
    let outcome = aporia_sandbox::exec_in(
        &rig.workspace,
        &ExecSpec::new(vec![
            fixture().to_string(),
            "put".to_string(),
            marker.to_str().expect("utf8").to_string(),
            "ran".to_string(),
        ])
        .with_isolation(rig.policy(), &launcher),
    );
    assert!(
        matches!(outcome.status, ExecStatus::LaunchFailed(_)),
        "{:?}",
        outcome.status
    );
    assert_eq!(outcome.isolation.level, IsolationLevel::Refused);
    assert!(
        !marker.exists(),
        "an unisolated command ran although isolation was required"
    );
    assert!(outcome.stdout.text.is_empty());
}

#[test]
fn a_degraded_run_happens_only_when_allowed_and_is_labelled_on_every_outcome() {
    let rig = rig("degraded");
    let secret = rig.temp.path().join("host-secret.txt");
    std::fs::write(&secret, "visible when degraded").expect("secret");
    let launcher = refusing_launcher(&rig);
    let policy = rig.policy().with_mode(IsolationMode::AllowDegraded);
    let outcome = aporia_sandbox::exec_in(
        &rig.workspace,
        &ExecSpec::new(vec![
            fixture().to_string(),
            "read".to_string(),
            secret.to_str().expect("utf8").to_string(),
        ])
        .with_isolation(policy, &launcher),
    );
    // It ran, and it could read the host file: that is what "degraded" means, and the report says so.
    assert!(
        outcome.stdout.text.contains("visible when degraded"),
        "{}",
        outcome.stdout.text
    );
    assert_eq!(outcome.isolation.level, IsolationLevel::Degraded);
    assert!(
        outcome.isolation.measured.is_empty(),
        "a degraded run claims no measurement"
    );
    assert!(
        outcome.isolation.describe().contains("DEGRADED"),
        "{}",
        outcome.isolation.describe()
    );
}

#[test]
fn a_working_directory_outside_the_exposures_is_refused_not_guessed() {
    let rig = rig("cwd");
    let elsewhere = rig.temp.path().join("elsewhere");
    std::fs::create_dir_all(&elsewhere).expect("dir");
    let outcome = aporia_sandbox::exec_in(
        &elsewhere,
        &ExecSpec::new(vec![fixture().to_string(), "cwd".to_string()])
            .with_isolation(rig.policy(), Path::new(fixture())),
    );
    assert!(
        matches!(outcome.status, ExecStatus::LaunchFailed(_)),
        "{:?}",
        outcome.status
    );
    assert_eq!(outcome.isolation.level, IsolationLevel::Refused);
}

// ---------------------------------------------------------------------------------------------
// What the isolation does not hide
// ---------------------------------------------------------------------------------------------

#[test]
fn what_is_exposed_is_readable_and_the_kernel_is_shared() {
    require_isolation!();
    let rig = rig("gaps");
    // The toolchain and system directories are readable by design.
    assert!(rig.probe(&["read", "/etc/passwd"]).starts_with("OK read"));
    // There is no virtual machine: the command runs on the host's kernel and can say which.
    let host = std::fs::read_to_string("/proc/sys/kernel/osrelease").expect("host kernel");
    assert_eq!(rig.probe(&["uname"]), format!("OK uname {}", host.trim()));
    // A system-call *denylist* is installed, not an allowlist, and the report says so: what it does
    // not name still reaches the kernel. `ptrace` is the example the docs give, so it is the one tested.
    let status = rig.run(&["status"]).stdout.text;
    assert!(status.contains("Seccomp:\t2"), "{status}");
    let outcome = rig.run(&["echo", "x"]);
    assert!(
        outcome
            .isolation
            .not_enforced
            .iter()
            .any(|gap| gap.contains("is a denylist") && gap.contains("`ptrace`")),
        "{:?}",
        outcome.isolation.not_enforced
    );
}

#[test]
fn a_command_can_read_and_leak_what_the_workspace_holds_when_the_network_is_granted() {
    require_isolation!();
    // Nothing here is a bug to fix: workspace content is the command's to read, and a granted network
    // is a way out for it. The grant is what the person approves; the report states it.
    let rig = rig("gap-exfiltration");
    let report = rig
        .run_with(
            rig.policy().with_network(NetworkAccess::Allowed),
            &["echo", "x"],
        )
        .isolation;
    assert!(
        report
            .not_enforced
            .iter()
            .any(|gap| gap.contains("anything it can read it can send"))
    );
}

// ---------------------------------------------------------------------------------------------
// The kernel layers: a system-call filter and a Landlock ruleset, measured and attacked from inside
// ---------------------------------------------------------------------------------------------

/// The Landlock ABI this kernel offers, or `None` where it has none (the tests then say so).
fn landlock_abi() -> Option<u32> {
    match aporia_hardening::landlock::abi() {
        Ok(abi) => Some(abi),
        Err(error) => {
            assert!(
                std::env::var_os("APORIA_REQUIRE_LANDLOCK").is_none(),
                "APORIA_REQUIRE_LANDLOCK is set but: {error}"
            );
            eprintln!("skipped Landlock assertions: {error}");
            None
        }
    }
}

/// What a probe made in this (unfiltered) test process answers: the control that shows the filter,
/// not the kernel, did the refusing inside.
fn outside(name: &str) -> String {
    match aporia_hardening::probe::attempt(name) {
        Ok(text) | Err(text) => text,
    }
}

#[test]
fn the_view_reports_what_each_kernel_layer_enforced_as_the_kernel_counts_it() {
    require_isolation!();
    let rig = rig("hardening-report");
    let outcome = rig.run(&["echo", "x"]);
    let report = &outcome.isolation;
    assert_eq!(report.level, IsolationLevel::Enforced);
    assert_eq!(report.fact("seccomp_status"), Some("enforced"));
    assert_eq!(report.fact("seccomp_mode"), Some("2"));
    assert_eq!(
        report.fact("seccomp"),
        Some("2"),
        "read from /proc, not remembered"
    );
    assert_eq!(report.fact("seccomp_filters"), Some("1"));
    assert!(
        report
            .fact("seccomp_denied")
            .and_then(|count| count.parse::<u32>().ok())
            .is_some_and(|count| count > 40),
        "{:?}",
        report.measured
    );
    assert!(
        report.describe().contains("seccomp denylist"),
        "{}",
        report.describe()
    );
    if let Some(abi) = landlock_abi() {
        assert_eq!(report.fact("landlock_status"), Some("enforced"));
        // The ABI in the report is the kernel's, not a constant of ours.
        assert_eq!(report.fact("landlock_abi"), Some(abi.to_string().as_str()));
        assert_eq!(report.fact("landlock_probe_list_root"), Some("denied"));
        let scoped = report
            .fact("landlock_scopes")
            .is_some_and(|scopes| scopes.contains("abstract_unix_socket"));
        assert_eq!(
            scoped,
            abi >= 6,
            "scopes exist from ABI 6: {:?}",
            report.measured
        );
        assert!(report.fact("landlock_rules").is_some_and(|n| n != "0"));
    } else {
        assert!(
            report
                .fact("landlock_status")
                .is_some_and(|status| status.starts_with("unsupported")),
            "{:?}",
            report.measured
        );
        assert!(
            report
                .not_enforced
                .iter()
                .any(|gap| gap.contains("no Landlock"))
        );
    }
}

#[test]
fn a_nested_user_namespace_is_refused_by_the_filter_not_by_a_missing_capability() {
    require_isolation!();
    let rig = rig("filter-userns");
    // Outside, an unprivileged process can create one: that is what the isolation itself uses, and
    // it is the way back to a full capability set inside it.
    assert!(
        outside("userns").starts_with("created"),
        "control: {}",
        outside("userns")
    );
    let answer = rig.probe(&["syscall", "userns"]);
    assert!(
        answer.starts_with("DENIED syscall errno 1 "),
        "EPERM from the filter: {answer}"
    );
}

#[test]
fn what_the_filter_names_is_refused_with_the_errno_it_documents() {
    require_isolation!();
    let rig = rig("filter-calls");
    for (name, expected, why) in [
        // `clone3` is answered ENOSYS so libc falls back to the `clone` the filter can inspect.
        ("clone3", "errno 38 ", "clone3 is not offered"),
        ("io_uring", "errno 1 ", "io_uring is refused"),
        ("keyctl", "errno 1 ", "keyrings are refused"),
    ] {
        let control = outside(name);
        assert!(
            !control.starts_with(expected),
            "{name}: this environment already answers `{control}` outside the view, so the \
             answer inside would prove nothing about the filter"
        );
        let answer = rig.probe(&["syscall", name]);
        assert!(
            answer.starts_with(&format!("DENIED syscall {expected}")),
            "{why}: {answer} (outside: {control})"
        );
    }
}

#[test]
fn ordinary_work_still_runs_under_the_filter() {
    require_isolation!();
    let rig = rig("filter-ordinary");
    // Threads, a child process, a socket, a file write: what a build or a test run does.
    assert_eq!(rig.probe(&["echo", "alive"]), "alive");
    assert!(rig.probe(&["loopback"]).starts_with("OK loopback"));
    let target = rig.workspace.join("under-filter.txt");
    assert!(
        rig.probe(&["put", target.to_str().expect("utf8"), "x"])
            .starts_with("OK put")
    );
    let outcome = rig.run(&["tasks", "4"]);
    assert!(
        outcome.stdout.text.contains("started 4 of 4"),
        "{}",
        outcome.stdout.text
    );
}

#[test]
fn landlock_refuses_what_the_mounts_would_have_allowed_and_keeps_what_the_view_exposes() {
    require_isolation!();
    if landlock_abi().is_none() {
        return;
    }
    let rig = rig("landlock-files");
    // `/proc` is mounted writable but belongs to the command's own PID namespace; the ruleset makes
    // it read-only. Writing a process's own name is allowed to its owner without it.
    let answer = rig.probe(&["put", "/proc/self/comm", "renamed"]);
    assert!(
        answer.starts_with("DENIED put") && answer.contains("Permission denied"),
        "{answer}"
    );
    // What the view exposes for writing is still writable: workspace, private temp, home, shared memory.
    for path in ["/tmp/ok", "/dev/shm/ok", "/home/aporia/ok", "/dev/null"] {
        let answer = rig.probe(&["put", path, "x"]);
        assert!(answer.starts_with("OK put"), "{path}: {answer}");
    }
    // The devices keep working for what a program does with them.
    assert!(rig.probe(&["list", "/dev"]).contains("urandom"));
}

#[test]
fn an_abstract_socket_on_a_shared_network_is_refused_where_landlock_can_scope_it() {
    require_isolation!();
    let Some(abi) = landlock_abi() else {
        return;
    };
    let rig = rig("landlock-abstract");
    let name = format!("aporia-landlock-{}", std::process::id());
    let address = std::os::unix::net::SocketAddr::from_abstract_name(&name).expect("name");
    let _listener = std::os::unix::net::UnixListener::bind_addr(&address).expect("abstract");
    // With the host's network granted the network namespace is shared, so the abstract socket is
    // *in* the command's namespace: nothing but Landlock stands between them.
    let mut argv = vec![fixture().to_string(), "abstract".to_string(), name.clone()];
    let outcome = aporia_sandbox::exec_in(
        &rig.workspace,
        &ExecSpec::new(std::mem::take(&mut argv))
            .with_timeout(20_000)
            .with_isolation(
                rig.policy().with_network(NetworkAccess::Allowed),
                Path::new(fixture()),
            ),
    );
    let answer = outcome.stdout.text.trim().to_string();
    if abi >= 6 {
        assert!(
            answer.starts_with("DENIED abstract") && answer.contains("Operation not permitted"),
            "ABI {abi} scopes abstract sockets: {answer}"
        );
        assert_eq!(
            outcome.isolation.fact("landlock_probe_abstract_socket"),
            Some("denied")
        );
    } else {
        // The honest answer on an older kernel: reachable, and the report names it as not enforced.
        assert!(answer.starts_with("OK abstract"), "ABI {abi}: {answer}");
        assert!(
            outcome
                .isolation
                .not_enforced
                .iter()
                .any(|gap| gap.contains("cannot scope abstract Unix sockets")),
            "{:?}",
            outcome.isolation.not_enforced
        );
    }
}

#[test]
fn hardening_can_be_required_and_is_then_met_or_the_command_does_not_run() {
    require_isolation!();
    let rig = rig("require-hardening");
    let outcome = rig.run_with(rig.policy().require_hardening(), &["echo", "ran"]);
    if landlock_abi().is_some() {
        assert!(
            matches!(outcome.status, ExecStatus::Completed),
            "{:?}",
            outcome.status
        );
        assert_eq!(outcome.stdout.text.trim(), "ran");
        assert_eq!(outcome.isolation.fact("landlock_status"), Some("enforced"));
    } else {
        assert!(
            matches!(outcome.status, ExecStatus::LaunchFailed(_)),
            "{:?}",
            outcome.status
        );
        assert!(outcome.stdout.text.is_empty());
    }
}

// ---------------------------------------------------------------------------------------------
// Descriptors the host process happened to hold
// ---------------------------------------------------------------------------------------------

/// A descriptor the host did not mean to hand over is a path to a file the view hides: reading it
/// needs no `open`, so neither the mounts nor Landlock can refuse it. The launcher must not pass one on.
#[test]
fn a_descriptor_the_host_left_open_does_not_reach_the_command() {
    require_isolation!();
    let rig = rig("inherited-fd");
    let secret = rig.temp.path().join("secret-outside-the-view");
    std::fs::write(&secret, "host secret").expect("secret");
    let file = std::fs::File::open(&secret).expect("open");
    // `std` opens everything close-on-exec; a shell's `exec 9<file`, or a C library, does not.
    rustix::io::fcntl_setfd(&file, rustix::io::FdFlags::empty()).expect("clear close-on-exec");
    let held = std::os::fd::AsRawFd::as_raw_fd(&file);
    assert!(held > 2);
    let line = rig.probe(&["fds"]);
    drop(file);
    assert_eq!(
        line, "OK fds []",
        "the command inherited descriptor {held} from the host: {line}"
    );
}

/// The record, not the prose, says what each protection did: every one of them has exactly one of the
/// four states, and the ones this machine measured are not claimed beyond what was measured.
#[test]
fn every_protection_has_one_state_and_the_json_carries_them() {
    require_isolation!();
    let outcome = rig("states").run(&["echo", "x"]);
    let report = &outcome.isolation;
    let names: Vec<&str> = report.protections.iter().map(|p| p.name).collect();
    assert_eq!(names, aporia_sandbox::protection::NAMES);
    let state = |name: &str| {
        report
            .protections
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.state)
            .expect(name)
    };
    for name in [
        "namespaces",
        "private_filesystem",
        "network",
        "privileges",
        "inherited_descriptors",
        "process_tree_kill",
    ] {
        assert_eq!(state(name), Enforced, "{name}: {report:?}");
    }
    // These two are enforced only where the kernel has them; either way the state is one of the two
    // honest ones and the measured fact agrees with it.
    for name in ["landlock", "seccomp"] {
        let measured = report.fact(&format!("{name}_status")).unwrap_or("");
        let expected = if measured == "enforced" {
            Enforced
        } else {
            Unsupported
        };
        assert_eq!(state(name), expected, "{name}: {measured}");
    }
    let json = report.to_json().to_compact();
    assert!(json.contains("\"protections\""), "{json}");
    assert!(json.contains("\"state\":\"enforced\""), "{json}");
    assert!(
        report.describe().contains("protections:"),
        "{}",
        report.describe()
    );
}

// ---------------------------------------------------------------------------------------------
// Landlock across ABI versions, emulated by capping what the ruleset handles
// ---------------------------------------------------------------------------------------------
//
// Only the kernel this runs on exists here, so an older one is emulated: the ruleset is built for
// at most ABI `n`, which is what a kernel of that version would let it ask for. What this cannot show
// is any other behaviour that kernel has; the report says `landlock_abi_cap` so that a record made
// this way cannot be mistaken for one made on an old kernel.

fn handled(outcome: &ExecOutcome) -> u64 {
    let text = outcome
        .isolation
        .fact("landlock_handled_fs")
        .unwrap_or("0x0");
    u64::from_str_radix(text.trim_start_matches("0x"), 16).expect("hex mask")
}

#[test]
fn each_landlock_abi_handles_exactly_the_rights_it_defines_and_the_view_still_works() {
    require_isolation!();
    let Some(kernel) = landlock_abi() else {
        return;
    };
    for abi in 1..=kernel.min(7) {
        let rig = rig(&format!("landlock-cap-{abi}"));
        let outcome = rig.run_with(rig.policy().with_landlock_abi_cap(abi), &["echo", "ok"]);
        assert_eq!(
            outcome.stdout.text.trim(),
            "ok",
            "ABI {abi}: {:?}",
            outcome.status
        );
        let report = &outcome.isolation;
        assert_eq!(
            report.fact("landlock_status"),
            Some("enforced"),
            "ABI {abi}"
        );
        assert_eq!(report.fact("landlock_abi"), Some(abi.to_string().as_str()));
        assert_eq!(
            report.fact("landlock_abi_cap"),
            Some(abi.to_string().as_str())
        );
        let mask = handled(&outcome);
        assert_eq!(mask & (1 << 13) != 0, abi >= 2, "REFER at ABI {abi}");
        assert_eq!(mask & (1 << 14) != 0, abi >= 3, "TRUNCATE at ABI {abi}");
        assert_eq!(mask & (1 << 15) != 0, abi >= 5, "IOCTL_DEV at ABI {abi}");
        assert_eq!(
            mask & 0x1fff,
            0x1fff,
            "the thirteen ABI 1 rights at ABI {abi}"
        );
        let scopes = report.fact("landlock_scopes").unwrap_or("");
        assert_eq!(
            scopes.contains("abstract_unix_socket"),
            abi >= 6,
            "ABI {abi}"
        );
        // Whatever the ABI, the ruleset is checked from inside and the answers agree.
        assert_eq!(report.fact("landlock_probe_list_root"), Some("denied"));
        assert_eq!(report.fact("landlock_probe_proc_write"), Some("denied"));
        assert_eq!(report.fact("landlock_probe_tmp_write"), Some("allowed"));
        if abi < 6 {
            assert!(
                report
                    .not_enforced
                    .iter()
                    .any(|gap| gap.contains(&format!("ABI {abi}"))),
                "ABI {abi} must name what it cannot scope: {:?}",
                report.not_enforced
            );
        }
    }
}

/// The one behaviour of ABI 1 that reaches ordinary work: a hard link or rename *between*
/// directories is refused until a ruleset can handle `REFER`. Cargo hard-links build products into
/// `target/debug`, and falls back to copying when it cannot.
#[test]
fn moving_a_file_between_directories_needs_abi_two() {
    require_isolation!();
    let Some(kernel) = landlock_abi() else {
        return;
    };
    for abi in [1, 2].into_iter().filter(|abi| *abi <= kernel) {
        let rig = rig(&format!("landlock-refer-{abi}"));
        std::fs::create_dir_all(rig.workspace.join("a")).expect("a");
        std::fs::create_dir_all(rig.workspace.join("b")).expect("b");
        std::fs::write(rig.workspace.join("a/file"), "x").expect("file");
        let workspace = rig.workspace.to_string_lossy().to_string();
        let run = |args: &[&str]| {
            let outcome = rig.run_with(rig.policy().with_landlock_abi_cap(abi), args);
            outcome.stdout.text.trim().to_string()
        };
        let link = run(&[
            "link",
            &format!("{workspace}/a/file"),
            &format!("{workspace}/b/file"),
        ]);
        let rename = run(&[
            "rename",
            &format!("{workspace}/a/file"),
            &format!("{workspace}/b/moved"),
        ]);
        let within = run(&[
            "rename",
            &format!("{workspace}/a/file"),
            &format!("{workspace}/a/renamed"),
        ]);
        if abi == 1 {
            assert!(
                link.starts_with("DENIED"),
                "ABI 1 link across directories: {link}"
            );
            assert!(
                rename.starts_with("DENIED"),
                "ABI 1 rename across directories: {rename}"
            );
        } else {
            assert!(link.starts_with("OK"), "ABI 2 link: {link}");
            assert!(rename.starts_with("OK"), "ABI 2 rename: {rename}");
        }
        // Inside one directory it works either way, so ordinary editing is not what ABI 1 breaks.
        if abi == 1 {
            assert!(
                within.starts_with("OK"),
                "rename within a directory at ABI 1: {within}"
            );
        }
    }
}

/// A kernel with no Landlock: the command still runs inside the rest of the view, the report says
/// `unsupported` and why, the protection list agrees, and a caller that requires the layer is refused.
#[test]
fn a_kernel_without_landlock_is_reported_unsupported_and_refused_when_required() {
    require_isolation!();
    let rig = rig("landlock-none");
    let outcome = rig.run_with(rig.policy().with_landlock_abi_cap(0), &["echo", "ran"]);
    assert_eq!(outcome.stdout.text.trim(), "ran", "{:?}", outcome.status);
    let report = &outcome.isolation;
    assert!(
        report
            .fact("landlock_status")
            .is_some_and(|status| status.starts_with("unsupported:")),
        "{:?}",
        report.measured
    );
    let landlock = report
        .protections
        .iter()
        .find(|p| p.name == "landlock")
        .expect("landlock protection");
    assert_eq!(landlock.state, Unsupported, "{landlock:?}");
    assert!(
        report
            .not_enforced
            .iter()
            .any(|gap| gap.contains("no Landlock"))
    );
    // The view's mounts still hold: nothing outside the exposures exists.
    assert_eq!(report.fact("root_filesystem"), Some("tmpfs"));

    let refused = rig.run_with(
        rig.policy().with_landlock_abi_cap(0).require_hardening(),
        &["echo", "must-not-run"],
    );
    assert!(
        matches!(refused.status, ExecStatus::LaunchFailed(_)),
        "{:?}",
        refused.status
    );
    assert!(refused.stdout.text.is_empty());
}

// ---------------------------------------------------------------------------------------------
// The strict system-call profile
// ---------------------------------------------------------------------------------------------

/// What the allowlist changes, measured against the same call under the default denylist: the
/// calls it does not list answer ENOSYS, the ones the denylist names are still refused, and ordinary
/// work (files, threads, a loopback server, a child process) is unaffected.
#[test]
fn the_strict_profile_refuses_what_the_denylist_allows_and_ordinary_work_still_runs() {
    require_isolation!();
    let rig = rig("strict");
    let strict = || rig.policy().with_seccomp(SeccompProfile::Allowlist);
    let run = |policy: IsolationPolicy, args: &[&str]| {
        rig.run_with(policy, args).stdout.text.trim().to_string()
    };

    // `personality` and `ptrace` are not named by the denylist and so work under it...
    for probe in ["personality", "ptrace"] {
        let under_denylist = run(rig.policy(), &["syscall", probe]);
        assert!(
            !under_denylist.contains("errno 38"),
            "{probe} is reachable under the denylist: {under_denylist}"
        );
        // ...and are answered ENOSYS (38) by the allowlist.
        let under_allowlist = run(strict(), &["syscall", probe]);
        assert!(
            under_allowlist.starts_with("DENIED") && under_allowlist.contains("errno 38"),
            "{probe} under the allowlist: {under_allowlist}"
        );
    }
    // The denylist's own entries stay refused, and a nested user namespace in particular.
    let userns = run(strict(), &["syscall", "userns"]);
    assert!(userns.starts_with("DENIED"), "{userns}");
    // Ordinary work.
    assert_eq!(run(strict(), &["echo", "fine"]), "fine");
    assert!(run(strict(), &["loopback"]).starts_with("OK loopback"));
    let outcome = rig.run_with(strict(), &["echo", "x"]);
    let report = &outcome.isolation;
    assert_eq!(report.fact("seccomp_profile"), Some("allowlist"));
    assert!(
        report
            .not_enforced
            .iter()
            .any(|gap| gap.contains("default-deny allowlist")),
        "{:?}",
        report.not_enforced
    );
    assert!(
        report
            .not_enforced
            .iter()
            .all(|gap| !gap.contains("is a denylist")),
        "the allowlist must not be described as a denylist"
    );
}

// ---------------------------------------------------------------------------------------------
// Exhaustion and kernel interfaces
// ---------------------------------------------------------------------------------------------

#[test]
fn a_full_private_tmp_stops_the_program_at_its_cap_and_the_host_disk_is_untouched() {
    require_isolation!();
    let rig = rig("tmp-full");
    // The cap is a tmpfs size, `DEFAULT_TMP_BYTES` (256 MiB); the program asks for half as much again.
    let answer = rig.probe(&["fill", "/tmp/fill", "384"]);
    let written: u64 = answer
        .strip_prefix("OK fill ")
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|number| number.parse().ok())
        .unwrap_or_else(|| panic!("no count in `{answer}`"));
    assert!(
        (1..=256).contains(&written),
        "the private /tmp took {written} MiB, past its cap: {answer}"
    );
    assert!(
        answer.contains("No space left") || answer.contains("os error 28"),
        "the write did not fail for want of space: {answer}"
    );
    assert!(
        !Path::new("/tmp/fill").exists(),
        "the program's /tmp must not be the host's"
    );
}

#[test]
fn kernel_interfaces_that_change_the_host_cannot_even_be_opened_for_writing() {
    require_isolation!();
    let rig = rig("kernel-write");
    // Nothing is written (the data is empty): the point is that the open is refused. Were one of
    // these to succeed the test fails, and nothing will have changed.
    for path in [
        "/proc/sysrq-trigger",
        "/proc/sys/kernel/core_pattern",
        "/proc/sys/kernel/hostname",
        "/proc/sys/vm/drop_caches",
        "/proc/sys/kernel/modprobe",
        "/proc/sys/fs/binfmt_misc/register",
        "/sys/kernel/uevent_helper",
        "/sys/fs/cgroup/cgroup.procs",
    ] {
        let answer = rig.probe(&["poke", path, ""]);
        assert!(
            answer.starts_with("DENIED"),
            "{path} could be opened for writing from inside the view: {answer}"
        );
    }
}

#[test]
fn memory_disk_and_log_devices_and_the_kernel_image_are_not_readable() {
    require_isolation!();
    let rig = rig("kernel-read");
    for path in [
        "/proc/kcore",
        "/dev/mem",
        "/dev/kmem",
        "/dev/kmsg",
        "/dev/sda",
        "/dev/nvme0n1",
        "/sys/kernel/security",
        "/proc/kmsg",
    ] {
        let answer = rig.probe(&["read", path]);
        assert!(
            answer.starts_with("DENIED"),
            "{path} was readable from inside the view: {}",
            answer.chars().take(120).collect::<String>()
        );
    }
}

#[test]
fn the_view_has_no_sys_and_a_proc_that_is_its_own() {
    require_isolation!();
    let rig = rig("proc-own");
    let sys = rig.probe(&["list", "/sys"]);
    assert!(
        sys.starts_with("DENIED") || sys == "OK list ",
        "/sys lists the host's kernel objects: {sys}"
    );
    // `/proc/1` is the program itself, and its root is the view's root, not the host's.
    let status = rig.probe(&["read", "/proc/1/status"]);
    assert!(
        status.contains("aporia") || status.contains("Name:"),
        "{status}"
    );
    let host_root_entry = rig.probe(&["list", "/proc/1/root/home"]);
    assert!(
        !host_root_entry.contains("user"),
        "/proc/1/root reached the host's /home: {host_root_entry}"
    );
}
