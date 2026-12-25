//! The Linux jail: a private view of the machine, built by the launcher out of namespaces.
//!
//! What the command gets, and how:
//!
//! | what | mechanism |
//! |---|---|
//! | its own uid/gid mapping, no real privilege | user namespace; every capability dropped, `no_new_privs` set |
//! | a filesystem that holds only what the policy exposed | mount namespace, a fresh `tmpfs` root, bind mounts, `pivot_root` |
//! | no network (default) | network namespace with nothing in it but a loopback the launcher brings up |
//! | no sight of, or signal to, the host's processes | PID namespace and a `/proc` that belongs to it |
//! | no shared memory or message queues with the host | IPC namespace |
//! | everything it started dies with it | the launcher stays as the PID namespace's init and ends when the command does, or when its own parent is killed; the kernel then kills the rest |
//! | its own ending: a signal it sends itself works | the command is the init's child, not process 1, for which the kernel drops such a signal (#157) |
//! | file access restated by the kernel's access check | a Landlock ruleset built from the same paths the mounts expose (`harden.rs`) |
//! | no mounting, no nested user namespace, no `bpf`, `io_uring`, keyrings, module loading | a seccomp **denylist** (`harden.rs`) |
//!
//! The launcher runs in two stages because a user namespace must be entered by a process that has
//! no other thread, and a PID namespace only applies to the *children* of the process that creates
//! it. Stage one creates the namespaces and a child; the child is process 1 of the new PID
//! namespace, builds the mount view, applies resource limits, locks privileges down, **checks its
//! own work from the inside**, and only then starts the command, waits for it, and passes on how it ended. The
//! waiting process is in the finished view with everything already given up, and the kernel lets nobody read
//! its memory or its descriptors, so it is no way out for the command. If any step fails the command is
//! never started and the launcher says why in its own words, which is how the host knows the
//! difference between "the command failed" and "the isolation could not be built".
//!
//! Everything here goes through `rustix`'s safe wrappers. This crate forbids `unsafe`. The two kernel
//! layers applied last, which have no safe wrapper, live in the `aporia-hardening` crate, the one
//! place in the workspace that may use it.
//!
//! What this is not, said once so the code does not have to repeat it: the system-call filter is a
//! **denylist**, so a flaw in a call it does not name is outside what it blocks; Landlock and the
//! filter exist only where the kernel has them, and where it does not the report says so (or, for a
//! caller that requires them, the command does not run); and everything is enforced by the kernel the
//! host is running, so a kernel that refuses user namespaces (a hardened distribution, a container
//! with the default seccomp profile) refuses the sandbox too, and the caller must fail closed or
//! accept a degraded run explicitly.

use crate::limits::{LAUNCHER_FAILURE, LAUNCHER_PREFIX, LaunchArgs, apply_limits};
use rustix::fs::{StatVfsMountFlags, statvfs};
use rustix::mount::{
    MountFlags, MountPropagationFlags, UnmountFlags, mount, mount_bind, mount_change,
    mount_remount, unmount,
};
use rustix::process::{Signal, getpid, getuid, pivot_root, set_parent_process_death_signal};
use rustix::thread::{
    CapabilitySet, CapabilitySets, UnshareFlags, capabilities, clear_ambient_capability_set,
    configure_capability_in_ambient_set, remove_capability_from_bounding_set, set_capabilities,
    set_no_new_privs,
};
use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Everything the isolated view needs, parsed from the launcher's command line.
#[derive(Clone, Debug)]
pub(crate) struct IsolationArgs {
    pub network_denied: bool,
    pub scratch: PathBuf,
    pub read_only: Vec<PathBuf>,
    pub read_write: Vec<PathBuf>,
    pub home: Option<PathBuf>,
    pub tmp_bytes: u64,
    pub cwd: PathBuf,
    pub report: PathBuf,
    /// Refuse to start the command when a hardening layer is unavailable (see `crate::harden`).
    pub require_hardening: bool,
    /// Use at most this Landlock ABI (`Some(0)`: none), to measure what an older kernel would do.
    pub landlock_abi_cap: Option<u32>,
    /// A cgroup directory the host made for this command; the launcher joins it first.
    pub cgroup: Option<PathBuf>,
    /// The host's filtering proxy, as a Unix socket. When set the view still has an empty network
    /// namespace, and the launcher relays [`PROXY_PORT`] on its loopback to this socket.
    pub net_proxy: Option<PathBuf>,
    pub seccomp: crate::isolation::SeccompProfile,
}

/// The files of `/etc` a dynamically linked program, a name lookup and a time-zone conversion need.
/// Nothing that holds a secret is on the list: `shadow`, `ssh`, `ssl/private`, `sudoers` and
/// `hostname`-style identifiers are not here.
pub(crate) const ETC_FILES: [&str; 9] = [
    "/etc/ld.so.cache",
    "/etc/ld.so.conf",
    "/etc/ld.so.conf.d",
    "/etc/passwd",
    "/etc/group",
    "/etc/nsswitch.conf",
    "/etc/localtime",
    "/etc/alternatives",
    "/etc/ssl/certs",
];

/// The device nodes a program legitimately uses. `/dev/tty` is absent on purpose: the command has
/// no controlling terminal.
pub(crate) const DEVICES: [&str; 5] = [
    "/dev/null",
    "/dev/zero",
    "/dev/full",
    "/dev/random",
    "/dev/urandom",
];

/// The capabilities stage two needs to build the view, kept across the `exec` that starts it by
/// putting them in the ambient set. They are all dropped before the command starts.
fn setup_capabilities() -> CapabilitySet {
    CapabilitySet::SYS_ADMIN | CapabilitySet::NET_ADMIN | CapabilitySet::SETPCAP
}

fn fail(message: &str) -> i32 {
    eprintln!("{LAUNCHER_PREFIX} {message}");
    LAUNCHER_FAILURE
}

/// Run the launcher with isolation. Stage one unless the arguments say stage two.
pub(crate) fn run(parsed: &LaunchArgs, isolation: &IsolationArgs, raw: &[String]) -> i32 {
    if parsed.stage2 {
        stage_two(parsed, isolation)
    } else {
        stage_one(isolation, raw)
    }
}

/// What the kernel must allow for this to work, asked as questions the launcher can answer from its
/// own process. A failed question is a refusal the host reports, never a silent fallback.
fn stage_one(isolation: &IsolationArgs, raw: &[String]) -> i32 {
    // First, before any process of the command's tree exists: everything this launcher starts is
    // born in the cgroup, so no descendant is ever outside it. Writing `0` moves the writer.
    if let Some(cgroup) = &isolation.cgroup
        && let Err(error) = fs::write(cgroup.join("cgroup.procs"), "0")
    {
        return fail(&format!(
            "cannot join the cgroup {}: {error}",
            cgroup.display()
        ));
    }
    // Before the namespace exists: inside it an unmapped uid reads as 65534.
    let uid = getuid().as_raw();
    let gid = rustix::process::getgid().as_raw();
    // The PID namespace is entered in a second `unshare` below, after the relay's threads exist: once a
    // process has asked for a new PID namespace, the kernel refuses it any more threads.
    let mut flags = UnshareFlags::NEWUSER | UnshareFlags::NEWIPC | UnshareFlags::NEWUTS;
    if isolation.network_denied {
        flags |= UnshareFlags::NEWNET;
    }
    // `unshare` is deprecated upstream only because it is formally unsafe for flags that change what
    // a *thread* shares (`CLONE_FILES`, `CLONE_FS`). These are namespace flags, and this process has
    // started no thread. A multithreaded caller would get `EINVAL` for the user namespace, not
    // undefined behaviour.
    #[allow(deprecated)]
    if let Err(error) = rustix::thread::unshare(flags) {
        return fail(&format!(
            "cannot create the namespaces ({error}); this kernel or its policy refuses unprivileged user namespaces"
        ));
    }
    // One uid and one gid, mapped to themselves, so the command is not "root" and file ownership in
    // the workspace stays what the host sees. `setgroups` must be denied before a gid map is allowed.
    for (file, text) in [
        ("/proc/self/setgroups", "deny".to_string()),
        ("/proc/self/uid_map", format!("{uid} {uid} 1\n")),
        ("/proc/self/gid_map", format!("{gid} {gid} 1\n")),
    ] {
        if let Err(error) = fs::write(file, text) {
            return fail(&format!("cannot write {file}: {error}"));
        }
    }
    // With a filtering proxy, the one way out of the empty network namespace is a loopback port that
    // this process (outside the command's mount and PID namespaces, inside its network namespace) relays
    // to the host's socket. Started before the setup capabilities are made inheritable, so the relay's
    // threads never hold them, and before the PID namespace, because no thread can start after it.
    if let Some(socket) = &isolation.net_proxy
        && let Err(message) = start_relay(socket)
    {
        return fail(&message);
    }
    #[allow(deprecated)] // see the note on the first `unshare`
    if let Err(error) = rustix::thread::unshare(UnshareFlags::NEWPID) {
        return fail(&format!("cannot create the PID namespace ({error})"));
    }
    // Stage two is a new process (`exec` is the only way to get one without `unsafe`), and an exec
    // by a non-root uid drops its capabilities. Putting the ones it needs in the ambient set is what
    // lets it build the view.
    if let Err(error) = keep_setup_capabilities() {
        return fail(&format!("cannot keep the setup capabilities: {error}"));
    }
    let Ok(executable) = std::env::current_exe() else {
        return fail("cannot find the launcher's own executable");
    };
    // `raw` is what followed `__sandbox-launch`; stage two is the same command line plus a marker.
    let mut command = Command::new(executable);
    command.arg(crate::limits::LAUNCHER_ARG).arg("--stage2");
    command.args(raw);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return fail(&format!("cannot start the isolated stage: {error}")),
    };
    let status = match child.wait() {
        Ok(status) => status,
        Err(error) => return fail(&format!("cannot wait for the isolated stage: {error}")),
    };
    // Process 1 cannot die by the command's signal, so it wrote down which one it was.
    let ended_by = fs::read_to_string(ending_file(isolation))
        .ok()
        .and_then(|text| text.trim().parse().ok());
    if let Some(signal) = status.signal().or(ended_by) {
        // Die the way the command did, so the host sees `SIGXCPU`, not an exit code.
        if let Some(signal) = Signal::from_named_raw(signal) {
            let _ = rustix::process::kill_process(getpid(), signal);
        }
        return 128 + signal;
    }
    status.code().unwrap_or(LAUNCHER_FAILURE)
}

use crate::netfilter::RELAY_PORT as PROXY_PORT;

/// Connections the relay carries at once: each is a pair of threads, started before the view's PID
/// namespace exists because the kernel allows no new thread after it. A command that wants more
/// waits in the listen queue.
const RELAY_WORKERS: usize = 32;

/// Bring loopback up, listen on [`PROXY_PORT`], and start the threads that copy every connection to
/// the host's proxy socket. Returns once the listener exists, so the command's first connection finds
/// it.
fn start_relay(socket: &Path) -> Result<(), String> {
    use std::net::{Shutdown, TcpListener, TcpStream};
    use std::os::unix::net::UnixStream;
    use std::sync::{Arc, mpsc};
    bring_loopback_up()?;
    let listener = Arc::new(
        TcpListener::bind(("127.0.0.1", PROXY_PORT)).map_err(|error| {
            format!("cannot listen on 127.0.0.1:{PROXY_PORT} for the proxy relay: {error}")
        })?,
    );
    let spawn = |name: String, body: Box<dyn FnOnce() + Send>| {
        std::thread::Builder::new()
            .name(name)
            .stack_size(128 * 1024)
            .spawn(move || {
                drop_thread_capabilities();
                body();
            })
            .map(|_| ())
            .map_err(|error| format!("cannot start the proxy relay: {error}"))
    };
    for index in 0..RELAY_WORKERS {
        let (to_helper, inbox) = mpsc::channel::<(UnixStream, TcpStream)>();
        let (done, finished) = mpsc::channel::<()>();
        // The helper carries the answer back: host proxy to command.
        spawn(
            format!("aporia-relay-back-{index}"),
            Box::new(move || {
                for (from, to) in inbox {
                    copy_until_closed(&from, &to);
                    let _ = to.shutdown(Shutdown::Both);
                    let _ = done.send(());
                }
            }),
        )?;
        // The worker accepts, connects to the host, and carries the request: command to host proxy.
        let listener = Arc::clone(&listener);
        let socket = socket.to_path_buf();
        spawn(
            format!("aporia-relay-{index}"),
            Box::new(move || {
                loop {
                    let Ok((client, _)) = listener.accept() else {
                        // A persistent error (no descriptors left) must not spin every worker.
                        std::thread::sleep(std::time::Duration::from_millis(20));
                        continue;
                    };
                    let Ok(upstream) = UnixStream::connect(&socket) else {
                        continue; // dropped: the command sees a reset
                    };
                    let (Ok(back_from), Ok(back_to)) = (upstream.try_clone(), client.try_clone())
                    else {
                        continue;
                    };
                    if to_helper.send((back_from, back_to)).is_err() {
                        return;
                    }
                    copy_until_closed(&client, &upstream);
                    let _ = upstream.shutdown(Shutdown::Write);
                    // Wait for the answer to finish before taking another connection.
                    if finished.recv().is_err() {
                        return;
                    }
                }
            }),
        )?;
    }
    Ok(())
}

/// Copy `from` to `to` until `from` reaches its end or either fails.
fn copy_until_closed(mut from: impl std::io::Read, mut to: impl std::io::Write) {
    let mut buffer = [0_u8; 16 * 1024];
    while let Ok(read) = from.read(&mut buffer) {
        if read == 0 || to.write_all(&buffer[..read]).is_err() {
            break;
        }
    }
}

/// Capabilities belong to a thread: a relay thread needs none, and has none.
fn drop_thread_capabilities() {
    let none = CapabilitySets {
        effective: CapabilitySet::empty(),
        permitted: CapabilitySet::empty(),
        inheritable: CapabilitySet::empty(),
    };
    let _ = clear_ambient_capability_set();
    let _ = set_capabilities(None, none);
}

fn keep_setup_capabilities() -> Result<(), String> {
    let wanted = setup_capabilities();
    let mut sets = capabilities(None).map_err(|error| error.to_string())?;
    sets.inheritable |= wanted;
    set_capabilities(None, sets).map_err(|error| error.to_string())?;
    for capability in [
        CapabilitySet::SYS_ADMIN,
        CapabilitySet::NET_ADMIN,
        CapabilitySet::SETPCAP,
    ] {
        configure_capability_in_ambient_set(capability, true).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Where process 1 writes the number of the signal that ended the command, next to the report and as
/// invisible to the command.
fn ending_file(isolation: &IsolationArgs) -> PathBuf {
    isolation.report.with_extension("ending")
}

/// Start the command and stay until it ends, as the init of its PID namespace: take in every orphan it
/// leaves, then return its status. A signal's number goes to `ending`, for stage one to die by.
///
/// By now this process has the view, the limits, the filters and the (absent) privileges the command gets.
/// What it still has more is its memory and the open `ending`; not being dumpable is what makes the kernel
/// refuse both to a process of the same user.
fn start_and_wait(argv: &[String], mut ending: fs::File) -> i32 {
    use rustix::process::{DumpableBehavior, WaitOptions, set_dumpable_behavior, wait};
    let Some(program) = argv.first() else {
        return fail("no command after `--`");
    };
    if let Err(error) = set_dumpable_behavior(DumpableBehavior::NotDumpable) {
        return fail(&format!("cannot close process 1 to the command: {error}"));
    }
    let child = match Command::new(program).args(&argv[1..]).spawn() {
        Ok(child) => child.id(),
        Err(error) => {
            eprintln!("{LAUNCHER_PREFIX} cannot start `{program}`: {error}");
            return 127;
        }
    };
    loop {
        match wait(WaitOptions::empty()) {
            Ok(Some((pid, status))) if pid.as_raw_nonzero().get().unsigned_abs() == child => {
                if let Some(signal) = status.terminating_signal() {
                    if let Err(error) = write!(ending, "{signal}") {
                        return fail(&format!("cannot say how the command ended: {error}"));
                    }
                    return 128 + signal;
                }
                return status.exit_status().unwrap_or(LAUNCHER_FAILURE);
            }
            Ok(_) | Err(rustix::io::Errno::INTR) => {}
            Err(error) => return fail(&format!("cannot wait for the command: {error}")),
        }
    }
}

/// Process 1 of the new PID namespace: build the view, check it, start the command in it.
fn stage_two(parsed: &LaunchArgs, isolation: &IsolationArgs) -> i32 {
    // If stage one dies (the host's timeout kills it), this process dies, and the kernel ends every
    // process in the namespace with it. This is what makes a daemonised grandchild die too.
    if let Err(error) = set_parent_process_death_signal(Some(Signal::KILL)) {
        return fail(&format!("cannot arm the parent-death signal: {error}"));
    }
    // Counted before this process opens anything of its own: whatever is open now was inherited.
    let inherited = aporia_hardening::descriptors::open_beyond_stdio().len();
    let mut report = match fs::File::create(&isolation.report) {
        Ok(file) => file,
        Err(error) => {
            return fail(&format!(
                "cannot open the report file {}: {error}",
                isolation.report.display()
            ));
        }
    };
    let ending = match fs::File::create(ending_file(isolation)) {
        Ok(file) => file,
        Err(error) => return fail(&format!("cannot open the ending file: {error}")),
    };
    if let Err(message) = build_view(isolation) {
        return fail(&message);
    }
    if let Err(message) = apply_limits(&parsed.limits) {
        return fail(&message);
    }
    if isolation.network_denied
        && let Err(message) = bring_loopback_up()
    {
        return fail(&message);
    }
    if let Err(message) = drop_privileges() {
        return fail(&message);
    }
    // Last, because both layers are irreversible and everything above needed what they take away.
    let hardening = match crate::harden::apply(isolation, isolation.require_hardening) {
        Ok(hardening) => hardening,
        Err(message) => return fail(&message),
    };
    let mut measured = measure();
    measured.push(("inherited_descriptors".to_string(), inherited.to_string()));
    measured.push((
        "rlimits_applied".to_string(),
        parsed.limits.len().to_string(),
    ));
    measured.extend(hardening.facts);
    if let Err(message) =
        verify(&measured, isolation).and_then(|()| crate::harden::verify(&measured))
    {
        return fail(&format!(
            "the finished view failed its own check: {message}"
        ));
    }
    let line = measured
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join("\n");
    if report
        .write_all(line.as_bytes())
        .and_then(|()| report.flush())
        .is_err()
    {
        return fail("cannot write the isolation report");
    }
    drop(report);
    start_and_wait(&parsed.command, ending)
}

/// Mount flags that keep what the source mount already forbids. An unprivileged remount may not
/// *clear* a flag the host's mount carries (`nosuid`, `nodev`, `noexec`), so they are read and
/// passed back.
fn inherited_flags(source: &Path) -> MountFlags {
    let mut flags = MountFlags::empty();
    if let Ok(stat) = statvfs(source) {
        for (host, mount_flag) in [
            (StatVfsMountFlags::NOSUID, MountFlags::NOSUID),
            (StatVfsMountFlags::NODEV, MountFlags::NODEV),
            (StatVfsMountFlags::NOEXEC, MountFlags::NOEXEC),
            (StatVfsMountFlags::NOATIME, MountFlags::NOATIME),
            (StatVfsMountFlags::NODIRATIME, MountFlags::NODIRATIME),
            (StatVfsMountFlags::RELATIME, MountFlags::RELATIME),
        ] {
            if stat.f_flag.contains(host) {
                flags |= mount_flag;
            }
        }
    }
    flags
}

fn io_error(what: &str, path: &Path, error: impl std::fmt::Display) -> String {
    format!("{what} {}: {error}", path.display())
}

/// Make `source` appear at the same path under `root`. A symlink is recreated, not followed, so
/// `/bin -> usr/bin` keeps meaning what it means.
fn expose(root: &Path, source: &Path, read_only: bool) -> Result<(), String> {
    let Ok(meta) = fs::symlink_metadata(source) else {
        // A directory that does not exist on this machine (`/lib64`, `/sbin`) is nothing to expose.
        return Ok(());
    };
    let destination = root.join(source.strip_prefix("/").unwrap_or(source));
    if meta.file_type().is_symlink() {
        let target = fs::read_link(source)
            .map_err(|error| io_error("cannot read the link", source, error))?;
        make_parent(&destination)?;
        if fs::symlink_metadata(&destination).is_err() {
            symlink(&target, &destination)
                .map_err(|error| io_error("cannot recreate the link", &destination, error))?;
        }
        return Ok(());
    }
    // Already visible through an exposure of a parent on the same filesystem: nothing to add, and
    // creating a mount point inside a read-only mount would fail.
    if let Some(parent) = destination.parent()
        && fs::symlink_metadata(&destination).is_err()
        && is_inside_read_only_mount(root, parent)
    {
        return Ok(());
    }
    if meta.is_dir() {
        fs::create_dir_all(&destination)
            .map_err(|error| io_error("cannot create the mount point", &destination, error))?;
    } else {
        make_parent(&destination)?;
        if fs::symlink_metadata(&destination).is_err() {
            fs::File::create(&destination)
                .map_err(|error| io_error("cannot create the mount point", &destination, error))?;
        }
    }
    mount_bind(source, &destination).map_err(|error| io_error("cannot bind", source, error))?;
    let mut flags =
        MountFlags::BIND | MountFlags::NOSUID | MountFlags::NODEV | inherited_flags(source);
    if read_only {
        flags |= MountFlags::RDONLY;
    }
    mount_remount(&destination, flags, "")
        .map_err(|error| io_error("cannot restrict the mount of", source, error))?;
    Ok(())
}

fn make_parent(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| io_error("cannot create the directory", parent, error))?;
    }
    Ok(())
}

/// Whether `directory` (under `root`) is on a read-only mount the launcher itself made. Writing a
/// mount point there would fail, and the content is already visible.
fn is_inside_read_only_mount(root: &Path, directory: &Path) -> bool {
    let Ok(stat) = statvfs(directory) else {
        return false;
    };
    directory.starts_with(root) && stat.f_flag.contains(StatVfsMountFlags::RDONLY)
}

/// Mount a `tmpfs` at `target`, creating the directory.
fn mount_tmpfs(
    target: &Path,
    flags: MountFlags,
    options: &std::ffi::CStr,
    what: &str,
) -> Result<(), String> {
    fs::create_dir_all(target).map_err(|error| io_error("cannot create", target, error))?;
    mount("tmpfs", target, "tmpfs", flags, options)
        .map_err(|error| format!("cannot mount {what}: {error}"))
}

/// Build the new root and switch to it. After this function the host's filesystem is not reachable
/// from this process: the old root is unmounted, not merely hidden.
fn build_view(isolation: &IsolationArgs) -> Result<(), String> {
    #[allow(deprecated)]
    rustix::thread::unshare(UnshareFlags::NEWNS)
        .map_err(|error| format!("cannot create a mount namespace: {error}"))?;
    // Nothing mounted from here on may propagate back to the host's namespace.
    mount_change(
        "/",
        MountPropagationFlags::REC | MountPropagationFlags::PRIVATE,
    )
    .map_err(|error| format!("cannot make the mounts private: {error}"))?;

    let root = isolation.scratch.join("root");
    let private = MountFlags::NOSUID | MountFlags::NODEV;
    mount_tmpfs(&root, private, c"size=16m,mode=755", "the new root")?;
    mount_private_directories(&root, isolation)?;

    // The exposures come after the private `/tmp`, so that a workspace that lives under a temporary
    // directory (most test and CI runs) is mounted over it instead of being hidden by it.
    // Read-only inputs first, shortest path first, so that a parent is in place before a child.
    let mut inputs: Vec<&PathBuf> = isolation.read_only.iter().collect();
    inputs.sort_by_key(|path| path.components().count());
    for path in inputs {
        expose(&root, path, true)?;
    }
    for path in &isolation.read_write {
        expose(&root, path, false)?;
    }
    mount_devices(&root)?;
    // `/etc`: a short list of files, never the directory. Names resolve only when the network is
    // the host's.
    for file in ETC_FILES {
        expose(&root, Path::new(file), true)?;
    }
    if !isolation.network_denied {
        for file in ["/etc/resolv.conf", "/etc/hosts"] {
            expose(&root, Path::new(file), true)?;
        }
    }
    // `/proc` belongs to the new PID namespace: the command sees itself and its own children.
    let proc = root.join("proc");
    fs::create_dir_all(&proc).map_err(|error| io_error("cannot create", &proc, error))?;
    mount(
        "proc",
        &proc,
        "proc",
        MountFlags::NOSUID | MountFlags::NODEV | MountFlags::NOEXEC,
        None::<&std::ffi::CStr>,
    )
    .map_err(|error| format!("cannot mount /proc: {error}"))?;
    switch_root(&root, &isolation.cwd)
}

/// A temporary directory only this command has, and a home that holds nothing of the user's.
fn mount_private_directories(root: &Path, isolation: &IsolationArgs) -> Result<(), String> {
    let private = MountFlags::NOSUID | MountFlags::NODEV;
    let tmp = root.join(crate::isolation::SANDBOX_TMP.trim_start_matches('/'));
    let tmp_options = std::ffi::CString::new(format!("size={},mode=1777", isolation.tmp_bytes))
        .map_err(|error| format!("bad temporary size: {error}"))?;
    mount_tmpfs(&tmp, private, tmp_options.as_c_str(), "the private /tmp")?;
    let home = root.join(crate::isolation::SANDBOX_HOME.trim_start_matches('/'));
    match &isolation.home {
        Some(host_home) => {
            fs::create_dir_all(&home).map_err(|error| io_error("cannot create", &home, error))?;
            mount_bind(host_home, &home)
                .map_err(|error| io_error("cannot bind the private home", host_home, error))?;
            mount_remount(
                &home,
                MountFlags::BIND | private | inherited_flags(host_home),
                "",
            )
            .map_err(|error| io_error("cannot restrict the private home", host_home, error))
        }
        None => mount_tmpfs(&home, private, c"size=64m,mode=700", "an empty home"),
    }
}

/// `/dev`: a small tmpfs, the handful of device nodes a program uses, and shared memory.
fn mount_devices(root: &Path) -> Result<(), String> {
    let dev = root.join("dev");
    mount_tmpfs(
        &dev,
        MountFlags::NOSUID | MountFlags::NOEXEC,
        c"size=1m,mode=755",
        "/dev",
    )?;
    for device in DEVICES {
        let destination = root.join(&device[1..]);
        fs::File::create(&destination)
            .map_err(|error| io_error("cannot create", &destination, error))?;
        mount_bind(device, &destination)
            .map_err(|error| io_error("cannot bind the device", Path::new(device), error))?;
    }
    for (name, target) in [
        ("fd", "/proc/self/fd"),
        ("stdin", "/proc/self/fd/0"),
        ("stdout", "/proc/self/fd/1"),
        ("stderr", "/proc/self/fd/2"),
    ] {
        symlink(target, dev.join(name)).map_err(|error| io_error("cannot link", &dev, error))?;
    }
    mount_tmpfs(
        &dev.join("shm"),
        MountFlags::NOSUID | MountFlags::NODEV | MountFlags::NOEXEC,
        c"size=64m,mode=1777",
        "/dev/shm",
    )
}

/// Swap roots, then let go of the old one entirely.
fn switch_root(root: &Path, cwd: &Path) -> Result<(), String> {
    let old = root.join(".old");
    fs::create_dir_all(&old).map_err(|error| io_error("cannot create", &old, error))?;
    pivot_root(root, &old).map_err(|error| format!("cannot switch roots: {error}"))?;
    std::env::set_current_dir("/")
        .map_err(|error| format!("cannot enter the new root: {error}"))?;
    unmount("/.old", UnmountFlags::DETACH)
        .map_err(|error| format!("cannot release the host's filesystem: {error}"))?;
    let _ = fs::remove_dir("/.old");
    // Nothing is created at the top of the view from here on.
    mount_remount(
        "/",
        MountFlags::BIND | MountFlags::RDONLY | MountFlags::NOSUID | MountFlags::NODEV,
        "",
    )
    .map_err(|error| format!("cannot make the root read-only: {error}"))?;
    let _ = rustix::system::sethostname(b"aporia-sandbox");
    std::env::set_current_dir(cwd).map_err(|error| {
        format!(
            "the working directory {} is not inside the view: {error}",
            cwd.display()
        )
    })
}

/// The new network namespace starts with a loopback that is down; a project's own test server on
/// `127.0.0.1` needs it up. This is a hand-built `RTM_NEWLINK` message to the kernel's routing
/// socket, which `std` does not wrap and which needs no `unsafe` through `rustix`.
fn bring_loopback_up() -> Result<(), String> {
    use rustix::net::RecvFlags;
    use rustix::net::{AddressFamily, SendFlags, SocketType, recv, send, socket};
    const RTM_NEWLINK: u16 = 16;
    const NLM_F_REQUEST: u16 = 1;
    const NLM_F_ACK: u16 = 4;
    const IFF_UP: u32 = 1;
    let socket = socket(
        AddressFamily::NETLINK,
        SocketType::RAW,
        None, // NETLINK_ROUTE, the default
    )
    .map_err(|error| format!("cannot open a routing socket: {error}"))?;
    let mut message = Vec::with_capacity(32);
    message.extend_from_slice(&32_u32.to_ne_bytes()); // nlmsg_len
    message.extend_from_slice(&RTM_NEWLINK.to_ne_bytes()); // nlmsg_type
    message.extend_from_slice(&(NLM_F_REQUEST | NLM_F_ACK).to_ne_bytes()); // nlmsg_flags
    message.extend_from_slice(&1_u32.to_ne_bytes()); // nlmsg_seq
    message.extend_from_slice(&0_u32.to_ne_bytes()); // nlmsg_pid
    message.push(0); // ifi_family: AF_UNSPEC
    message.push(0); // padding
    message.extend_from_slice(&0_u16.to_ne_bytes()); // ifi_type
    message.extend_from_slice(&1_i32.to_ne_bytes()); // ifi_index: `lo` is always interface 1
    message.extend_from_slice(&IFF_UP.to_ne_bytes()); // ifi_flags
    message.extend_from_slice(&IFF_UP.to_ne_bytes()); // ifi_change
    send(&socket, &message, SendFlags::empty())
        .map_err(|error| format!("cannot ask for loopback to be brought up: {error}"))?;
    let mut reply = [0_u8; 128];
    let (read, _) = recv(&socket, &mut reply, RecvFlags::empty())
        .map_err(|error| format!("no answer to the loopback request: {error}"))?;
    // An NLMSG_ERROR (type 2) with errno 0 is the acknowledgement.
    if read >= 20 && u16::from_ne_bytes([reply[4], reply[5]]) == 2 {
        let errno = i32::from_ne_bytes([reply[16], reply[17], reply[18], reply[19]]);
        if errno != 0 {
            return Err(format!(
                "the kernel refused to bring loopback up (error {})",
                -errno
            ));
        }
    }
    Ok(())
}

/// No capability, no way to gain one. Done last, because everything before needed them.
fn drop_privileges() -> Result<(), String> {
    for bit in 0..64_u32 {
        let capability = CapabilitySet::from_bits_retain(1_u64 << bit);
        // A bit the kernel does not know is `EINVAL`: that is the end of the list, not a failure.
        if let Err(error) = remove_capability_from_bounding_set(capability)
            && error != rustix::io::Errno::INVAL
        {
            return Err(format!(
                "cannot shrink the bounding set (bit {bit}): {error}"
            ));
        }
    }
    clear_ambient_capability_set()
        .map_err(|error| format!("cannot clear ambient capabilities: {error}"))?;
    set_capabilities(
        None,
        CapabilitySets {
            effective: CapabilitySet::empty(),
            permitted: CapabilitySet::empty(),
            inheritable: CapabilitySet::empty(),
        },
    )
    .map_err(|error| format!("cannot drop capabilities: {error}"))?;
    set_no_new_privs(true).map_err(|error| format!("cannot set no_new_privs: {error}"))?;
    Ok(())
}

/// Read the finished view back from the kernel. These are the numbers the record keeps, so they
/// are read from `/proc`, not remembered from what was asked for.
fn measure() -> Vec<(String, String)> {
    let mut facts = Vec::new();
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map_or_else(|| "unknown".to_string(), |rest| rest.trim().to_string())
    };
    facts.push((
        "pid".to_string(),
        getpid().as_raw_nonzero().get().to_string(),
    ));
    facts.push(("uid".to_string(), getuid().as_raw().to_string()));
    for (key, name) in [
        ("capabilities_effective", "CapEff:"),
        ("capabilities_permitted", "CapPrm:"),
        ("capabilities_bounding", "CapBnd:"),
        ("capabilities_ambient", "CapAmb:"),
        ("no_new_privs", "NoNewPrivs:"),
        ("seccomp", "Seccomp:"),
    ] {
        facts.push((key.to_string(), field(name)));
    }
    // Where the kernel says this process is, for the host to compare with the cgroup it made.
    let membership = fs::read_to_string("/proc/self/cgroup")
        .unwrap_or_default()
        .lines()
        .find_map(|line| line.strip_prefix("0::"))
        .unwrap_or("")
        .to_string();
    facts.push(("cgroup_membership".to_string(), membership));
    let interfaces: Vec<String> = fs::read_to_string("/proc/net/dev")
        .unwrap_or_default()
        .lines()
        .skip(2)
        .filter_map(|line| line.split(':').next())
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect();
    facts.push(("network_interfaces".to_string(), interfaces.join(",")));
    let mountinfo = fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    facts.push(("mounts".to_string(), mountinfo.lines().count().to_string()));
    // Field 5 is the mount point, field 6 its options; the filesystem type follows the `-`.
    let root_type = mountinfo
        .lines()
        .find(|line| line.split_whitespace().nth(4) == Some("/"))
        .and_then(|line| line.split(" - ").nth(1))
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap_or("unknown");
    facts.push(("root_filesystem".to_string(), root_type.to_string()));
    let root_read_only = mountinfo
        .lines()
        .find(|line| line.split_whitespace().nth(4) == Some("/"))
        .and_then(|line| line.split_whitespace().nth(5))
        .is_some_and(|options| options.split(',').any(|option| option == "ro"));
    facts.push(("root_read_only".to_string(), root_read_only.to_string()));
    facts
}

/// The view must be what was asked for, or the command does not start.
fn verify(measured: &[(String, String)], isolation: &IsolationArgs) -> Result<(), String> {
    let get = |name: &str| {
        measured
            .iter()
            .find(|(key, _)| key == name)
            .map_or("", |(_, value)| value.as_str())
    };
    if get("pid") != "1" {
        return Err(format!(
            "not process 1 of its PID namespace (pid {})",
            get("pid")
        ));
    }
    for key in [
        "capabilities_effective",
        "capabilities_permitted",
        "capabilities_ambient",
    ] {
        if !get(key).trim_start_matches('0').is_empty() {
            return Err(format!("{key} is {}, not empty", get(key)));
        }
    }
    if !get("capabilities_bounding")
        .trim_start_matches('0')
        .is_empty()
    {
        return Err(format!(
            "the bounding set is {}, not empty",
            get("capabilities_bounding")
        ));
    }
    if get("no_new_privs") != "1" {
        return Err("no_new_privs is not set".to_string());
    }
    if get("inherited_descriptors") != "0" {
        return Err(format!(
            "{} descriptors inherited from the host were still open",
            get("inherited_descriptors")
        ));
    }
    if get("root_filesystem") != "tmpfs" || get("root_read_only") != "true" {
        return Err(format!(
            "the root is {} (read-only {}), not a read-only tmpfs",
            get("root_filesystem"),
            get("root_read_only")
        ));
    }
    if isolation.network_denied && get("network_interfaces") != "lo" {
        return Err(format!(
            "the network namespace holds {}, not only lo",
            get("network_interfaces")
        ));
    }
    Ok(())
}
