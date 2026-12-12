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
            .any(|gap| gap.contains("seccomp")),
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
    // The directories above an exposure exist only as the way to it: the parent of the workspace
    // lists the workspace and nothing else, so the host's layout is not there to walk.
    let parent = rig.temp.path().to_str().expect("utf8");
    let listing = rig.probe(&["list", parent]);
    assert_eq!(listing, "OK list workspace", "{listing}");
}

#[test]
fn the_whole_view_is_a_short_list() {
    require_isolation!();
    let rig = rig("fs-root");
    let listing = rig.probe(&["list", "/"]);
    let names: Vec<&str> = listing
        .strip_prefix("OK list ")
        .expect("listing")
        .split(',')
        .collect();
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
            !names.contains(&forbidden),
            "`/{forbidden}` is visible inside the view: {names:?}"
        );
    }
    assert!(names.contains(&"usr") && names.contains(&"proc") && names.contains(&"tmp"));
    // The files of `/etc` that hold identities and keys are not among the few that are exposed.
    let etc = rig.probe(&["list", "/etc"]);
    assert!(
        !etc.contains("shadow") && !etc.contains("ssh") && !etc.contains("sudoers"),
        "{etc}"
    );
    assert!(
        rig.probe(&["read", "/etc/shadow"]).starts_with("DENIED"),
        "/etc/shadow must not be there"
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
        seen, "OK pids [1]",
        "only the command itself exists: {seen}"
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
    // No syscall filter is installed, and the report says it is not.
    let status = rig.run(&["status"]).stdout.text;
    assert!(status.contains("Seccomp:\t0"), "{status}");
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
