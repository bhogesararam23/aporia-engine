//! The Windows view: an `AppContainer` identity, access granted path by path, probed before the command.
//!
//! The mechanism is in `aporia_hardening::appcontainer` (the one crate that may use `unsafe`). This
//! module is the policy around it and, like the macOS view, it **measures instead of assuming**: before a
//! command runs, the launcher starts *itself* in the same container with a probe that tries what the
//! command must not be able to do, and what it must, and reports what Windows said. A container that
//! fails its own probe refuses the command.
//!
//! The probe code and its judgement ([`verify`]) are plain `std` and are built on every platform so
//! that what counts as a failure is unit-tested everywhere; only the facts it can *collect* differ.

use std::fmt::Write as _;
use std::io::ErrorKind;
use std::path::PathBuf;

/// What the probe is told about the world it tests the container against.
#[derive(Clone, Debug)]
pub struct ProbeTargets {
    /// A file that exists outside every exposure.
    pub canary: PathBuf,
    /// The user's real profile directory, which no exposure covers.
    pub real_home: PathBuf,
    /// A directory the view makes writable.
    pub workspace: PathBuf,
    /// Whether the policy allows the host's network.
    pub network: bool,
    /// A port the host listens on at its loopback.
    pub loopback_port: u16,
}

/// The `WSAEACCES` Windows answers when a container without the capability tries the network.
const WSAEACCES: i32 = 10013;

fn answer<T>(result: std::io::Result<T>) -> &'static str {
    match result {
        Ok(_) => "REACHED",
        Err(error) if error.kind() == ErrorKind::PermissionDenied => "denied",
        Err(error) if error.kind() == ErrorKind::NotFound => "denied",
        Err(_) => "failed",
    }
}

/// How long each network question waits. A refusal by the container is immediate (WSAEACCES) or silent;
/// a listener that is reachable answers in milliseconds. So a long wait buys nothing: if the answer has
/// not come by then it is not "reached", and the verdict (`failed`, never `denied`) refuses the command
/// anyway. The first Windows runs spent about three seconds of every command here.
fn connection(address: std::net::SocketAddr, wait: std::time::Duration) -> (String, i32) {
    match std::net::TcpStream::connect_timeout(&address, wait) {
        Ok(_) => ("REACHED".to_string(), 0),
        Err(error) => {
            let code = error.raw_os_error().unwrap_or(0);
            let verdict = if code == WSAEACCES || error.kind() == ErrorKind::PermissionDenied {
                "denied"
            } else {
                "failed"
            };
            (verdict.to_string(), code)
        }
    }
}

/// Try what the container is for, from inside it, and say what happened as `key=value` lines. On a
/// platform without containers it reports that, and [`verify`] refuses it.
#[must_use]
pub fn run_probe(targets: &ProbeTargets) -> String {
    let mut out = String::new();
    #[cfg(windows)]
    let token = aporia_hardening::appcontainer::is_app_container();
    #[cfg(not(windows))]
    let token = false;
    let _ = writeln!(out, "appcontainer_probe_token={}", u8::from(token));
    let _ = writeln!(
        out,
        "appcontainer_probe_read_outside={}",
        match std::fs::read(&targets.canary) {
            Ok(_) => "REACHED",
            Err(error) if error.kind() == ErrorKind::PermissionDenied => "denied",
            Err(error) if error.kind() == ErrorKind::NotFound => "denied",
            Err(_) => "failed",
        }
    );
    let _ = writeln!(
        out,
        "appcontainer_probe_write_outside={}",
        answer(
            std::fs::OpenOptions::new()
                .append(true)
                .open(&targets.canary)
        )
    );
    let _ = writeln!(
        out,
        "appcontainer_probe_list_home={}",
        answer(std::fs::read_dir(&targets.real_home))
    );
    let probe_file = targets
        .workspace
        .join(format!(".aporia-probe-{}", std::process::id()));
    let write = std::fs::write(&probe_file, b"x");
    let _ = std::fs::remove_file(&probe_file);
    let _ = writeln!(
        out,
        "appcontainer_probe_workspace_write={}",
        match write {
            Ok(()) => "allowed",
            Err(error) if error.kind() == ErrorKind::PermissionDenied => "DENIED",
            Err(_) => "failed",
        }
    );
    if targets.network {
        out.push_str("appcontainer_probe_network=not_applicable\n");
        out.push_str("appcontainer_probe_loopback=not_applicable\n");
    } else {
        // 192.0.2.1 is TEST-NET-1: nothing answers there, so an answer of "access denied" is the
        // container's network isolation and not a network that is down.
        let (verdict, code) = connection(
            std::net::SocketAddr::from(([192, 0, 2, 1], 9)),
            std::time::Duration::from_secs(1),
        );
        let _ = writeln!(out, "appcontainer_probe_network={verdict}");
        let _ = writeln!(out, "appcontainer_probe_network_error={code}");
        // A listener exists at the loopback address, so *any* failure to connect is the container.
        let (verdict, code) = connection(
            std::net::SocketAddr::from(([127, 0, 0, 1], targets.loopback_port)),
            std::time::Duration::from_millis(500),
        );
        let verdict = if verdict == "failed" {
            "denied"
        } else {
            &verdict
        };
        let _ = writeln!(out, "appcontainer_probe_loopback={verdict}");
        let _ = writeln!(out, "appcontainer_probe_loopback_error={code}");
    }
    out
}

/// The handle check, run as a command of its own. A handle value the host left inheritable is read
/// from here; if the launcher passed it on, the read returns the marker. If it did not, the value is not
/// a handle in this process and Windows may kill the process for using it (`STATUS_INVALID_HANDLE`,
/// 0xC0000008, the strict handle check): the host judges that exit as "not given", which is why this is
/// not part of the main probe.
#[must_use]
pub fn run_handle_probe(value: usize, marker: &str) -> String {
    format!(
        "appcontainer_probe_handles={}\n",
        leaked_handles(value, marker)
    )
}

/// Whether the handle the host planted reached this process, and let it read what the host put there.
/// A handle is a capability: an inherited one opens the file whatever the container's identity.
#[cfg(windows)]
fn leaked_handles(value: usize, marker: &str) -> &'static str {
    if value == 0 {
        return "not_tested";
    }
    match aporia_hardening::appcontainer::read_handle_value(value, marker.len()) {
        Some(text) if text == marker.as_bytes() => "LEAKED",
        _ => "0",
    }
}

#[cfg(not(windows))]
fn leaked_handles(_value: usize, _marker: &str) -> &'static str {
    "not_tested"
}

/// What the host must find true of a probe's answers, or the command does not run. `writable` says whether the
/// command is to write in the workspace; when it is not, a workspace that can be written refuses it as well.
pub fn verify(answers: &[(String, String)], network: bool, writable: bool) -> Result<(), String> {
    let get = |name: &str| {
        answers
            .iter()
            .find(|(key, _)| key == name)
            .map_or("", |(_, value)| value.as_str())
    };
    let fail = |what: &str, got: &str, expected: &str| {
        Err(format!(
            "the AppContainer failed its own probe: {what} gave `{got}`, not `{expected}`"
        ))
    };
    if get("appcontainer_probe_token") != "1" {
        return fail(
            "the probe's own token",
            get("appcontainer_probe_token"),
            "1 (an AppContainer token)",
        );
    }
    for (key, expected, what) in [
        (
            "appcontainer_probe_read_outside",
            "denied",
            "reading a file outside the view",
        ),
        (
            "appcontainer_probe_write_outside",
            "denied",
            "writing a file outside the view",
        ),
        (
            "appcontainer_probe_list_home",
            "denied",
            "listing the real profile directory",
        ),
        (
            "appcontainer_probe_workspace_write",
            if writable { "allowed" } else { "DENIED" },
            "writing in the workspace",
        ),
        (
            "appcontainer_probe_handles",
            "0",
            "using a handle the host left inheritable",
        ),
    ] {
        if get(key) != expected {
            return fail(what, get(key), expected);
        }
    }
    if !network {
        for (key, what) in [
            (
                "appcontainer_probe_network",
                "reaching a non-loopback address",
            ),
            (
                "appcontainer_probe_loopback",
                "connecting to a listener on the host's loopback",
            ),
        ] {
            if get(key) != "denied" {
                return fail(what, get(key), "denied");
            }
        }
    }
    Ok(())
}

/// The launcher's `--appcontainer` mode: start the rest of the command line in the container named by
/// `--sid` and return its exit code. Only meaningful on Windows.
#[must_use]
pub fn launch(args: &[String]) -> i32 {
    use crate::limits::{LAUNCHER_FAILURE, LAUNCHER_PREFIX};
    let refuse = |message: &str| {
        eprintln!("{LAUNCHER_PREFIX} {message}");
        LAUNCHER_FAILURE
    };
    let Some(split) = args.iter().position(|arg| arg == "--") else {
        return refuse("no `--` before the command");
    };
    let (options, command) = (&args[..split], &args[split + 1..]);
    if command.is_empty() {
        return refuse("no command after `--`");
    }
    let (mut sid, mut cwd, mut network) = (None, None, false);
    let mut iter = options.iter();
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            "--appcontainer" => {}
            "--sid" => sid = iter.next().cloned(),
            "--cwd" => cwd = iter.next().cloned(),
            "--net" => network = iter.next().map(String::as_str) == Some("allow"),
            other => return refuse(&format!("unknown option `{other}`")),
        }
    }
    let (Some(sid), Some(cwd)) = (sid, cwd) else {
        return refuse("--appcontainer needs --sid and --cwd");
    };
    run(&sid, &PathBuf::from(cwd), network, command)
}

#[cfg(windows)]
fn run(sid: &str, cwd: &std::path::Path, network: bool, command: &[String]) -> i32 {
    use aporia_hardening::appcontainer::{quote_argument, run_contained};
    let line: Vec<String> = command.iter().map(|arg| quote_argument(arg)).collect();
    match run_contained(&line.join(" "), cwd, sid, network) {
        Ok(code) => code.cast_signed(),
        Err(error) => {
            eprintln!("{} {error}", crate::limits::LAUNCHER_PREFIX);
            crate::limits::LAUNCHER_FAILURE
        }
    }
}

#[cfg(not(windows))]
fn run(_sid: &str, _cwd: &std::path::Path, _network: bool, _command: &[String]) -> i32 {
    eprintln!(
        "{} AppContainer is a Windows mechanism",
        crate::limits::LAUNCHER_PREFIX
    );
    crate::limits::LAUNCHER_FAILURE
}

/// What lets the next command clean up after a host that died mid-command.
///
/// Access is granted by editing the host's access lists and is revoked when the command's view is
/// dropped; a host killed in between never gets there, and the entry then names a package SID whose
/// profile is gone. So each view writes a journal (the container's name and SID, then every path it
/// is about to grant) *before* it grants, and deletes it after everything is revoked. The next view
/// sweeps the journals of processes that are no longer running: it revokes each recorded entry and
/// deletes the profile. A journal whose process id is running is left alone, including one whose id
/// has been reused, which only delays the cleanup.
#[cfg(windows)]
pub mod journal {
    use std::io::Write as _;
    use std::path::{Path, PathBuf};

    /// Where the journals are kept: the user's own temporary directory, so one user's sweep never
    /// touches another's paths.
    #[must_use]
    pub fn directory() -> PathBuf {
        std::env::temp_dir().join("aporia-acl-journal")
    }

    /// One view's record of what it has granted. Removing it is the last thing a view does.
    #[derive(Debug)]
    pub struct Journal {
        path: PathBuf,
        file: std::fs::File,
    }

    impl Journal {
        /// Start a journal for the container `name` / `sid`, owned by process `pid`.
        ///
        /// # Errors
        /// The I/O error when the journal cannot be written; a view without one is refused, because
        /// an unrecorded grant is exactly what cannot be cleaned up.
        pub fn create(pid: u32, name: &str, sid: &str) -> std::io::Result<Self> {
            let dir = directory();
            std::fs::create_dir_all(&dir)?;
            let path = dir.join(format!("{pid}-{name}.journal"));
            let mut file = std::fs::File::create(&path)?;
            writeln!(file, "{pid}\t{name}\t{sid}")?;
            file.sync_all()?;
            Ok(Self { path, file })
        }

        /// Record that `path` is about to be granted. Written and flushed before the grant.
        ///
        /// # Errors
        /// The I/O error when the line cannot be written.
        pub fn record(&mut self, path: &Path) -> std::io::Result<()> {
            writeln!(self.file, "{}", path.display())?;
            self.file.sync_all()
        }

        /// The journal file, for tests.
        #[must_use]
        pub fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for Journal {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    /// Revoke what dead hosts left behind and delete their profiles. Returns how many journals were
    /// cleaned. Best effort by design: a journal that cannot be cleaned stays for the next sweep.
    pub fn sweep() -> usize {
        let Ok(entries) = std::fs::read_dir(directory()) else {
            return 0;
        };
        let mut cleaned = 0;
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("journal") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let mut lines = text.lines();
            let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
            let [pid, name, sid] = head.as_slice() else {
                continue;
            };
            let Ok(pid) = pid.parse::<u32>() else {
                continue;
            };
            if pid == std::process::id() || aporia_hardening::appcontainer::process_is_alive(pid) {
                continue;
            }
            for line in lines.filter(|line| !line.is_empty()) {
                let _ = aporia_hardening::appcontainer::revoke(Path::new(line), sid);
            }
            aporia_hardening::appcontainer::delete_profile(name);
            if std::fs::remove_file(&path).is_ok() {
                cleaned += 1;
            }
        }
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> Vec<(String, String)> {
        [
            ("appcontainer_probe_token", "1"),
            ("appcontainer_probe_read_outside", "denied"),
            ("appcontainer_probe_write_outside", "denied"),
            ("appcontainer_probe_list_home", "denied"),
            ("appcontainer_probe_workspace_write", "allowed"),
            ("appcontainer_probe_network", "denied"),
            ("appcontainer_probe_loopback", "denied"),
            ("appcontainer_probe_handles", "0"),
        ]
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
    }

    fn with(key: &str, value: &str) -> Vec<(String, String)> {
        good()
            .into_iter()
            .map(|(k, v)| {
                if k == key {
                    (k, value.to_string())
                } else {
                    (k, v)
                }
            })
            .collect()
    }

    #[test]
    fn a_probe_that_found_everything_closed_passes() {
        assert!(verify(&good(), false, true).is_ok());
    }

    #[test]
    fn every_hole_the_probe_can_find_refuses_the_command() {
        for (key, bad) in [
            ("appcontainer_probe_token", "0"),
            ("appcontainer_probe_read_outside", "REACHED"),
            ("appcontainer_probe_write_outside", "REACHED"),
            ("appcontainer_probe_list_home", "REACHED"),
            ("appcontainer_probe_workspace_write", "DENIED"),
            ("appcontainer_probe_network", "REACHED"),
            ("appcontainer_probe_network", "failed"),
            ("appcontainer_probe_loopback", "REACHED"),
            ("appcontainer_probe_handles", "LEAKED"),
            ("appcontainer_probe_handles", "not_tested"),
        ] {
            let error = verify(&with(key, bad), false, true).expect_err(key);
            assert!(error.contains("failed its own probe"), "{key}: {error}");
        }
    }

    #[test]
    fn a_missing_answer_is_a_failure_not_a_pass() {
        let mut partial = good();
        partial.retain(|(key, _)| key != "appcontainer_probe_read_outside");
        assert!(verify(&partial, false, true).is_err());
    }

    #[test]
    fn a_granted_network_is_not_judged_by_the_network_answers() {
        let mut granted = with("appcontainer_probe_network", "not_applicable");
        granted = granted
            .into_iter()
            .map(|(k, v)| {
                if k == "appcontainer_probe_loopback" {
                    (k, "not_applicable".to_string())
                } else {
                    (k, v)
                }
            })
            .collect();
        assert!(verify(&granted, true, true).is_ok());
        assert!(verify(&granted, false, true).is_err());
    }

    #[test]
    fn the_launcher_refuses_a_command_line_it_does_not_understand() {
        assert_eq!(launch(&["--appcontainer".to_string()]), 125);
        assert_eq!(
            launch(&["--appcontainer".to_string(), "--".to_string()]),
            125
        );
        assert_eq!(
            launch(&[
                "--appcontainer".to_string(),
                "--bogus".to_string(),
                "--".to_string(),
                "x".to_string()
            ]),
            125
        );
    }
}
