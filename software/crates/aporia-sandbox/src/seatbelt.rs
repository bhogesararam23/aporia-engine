//! The macOS view: a Seatbelt profile that denies everything and then names what a command may touch.
//!
//! macOS has no user, mount or PID namespaces an unprivileged process can create, so the Linux view
//! cannot be built there. What it has is the sandbox the system itself uses for its own services:
//! a profile written in SBPL and applied by `sandbox-exec` (deprecated as a command, still the
//! supported way to run the same kernel enforcement without linking against private C interfaces,
//! and so without `unsafe`). The profile is the policy: **file reads and writes are allowed only
//! under the named paths**, the network is refused unless granted, and everything else (`deny
//! default`) is refused, with the system's own `bsd.sb` imported for what a command-line program needs
//! to start at all (dyld, libc, a few sysctls).
//!
//! What this is not, said where it is used: the names and sizes of files outside the view can still
//! be `stat`ed (path resolution needs it); there is no PID namespace, so a descendant that leaves the
//! command's process group is not ended with it; and `sandbox-exec` is deprecated by Apple, so a future
//! macOS may remove it, in which case the sandbox refuses to run commands rather than run unisolated.
//!
//! **Measured, not assumed.** Before a command runs, the same profile is applied to a *probe*, which
//! tries what the command must not be able to do (read and write a file outside the view, list the
//! real home, reach a non-loopback address or a listener on the host's loopback) and what it must (write in the workspace), and reports what
//! the kernel said. A profile that fails its own probe refuses the command.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Everything the profile is built from.
#[derive(Clone, Debug)]
pub struct Spec {
    pub read_only: Vec<PathBuf>,
    pub read_write: Vec<PathBuf>,
    /// The binary the probe runs, which must be readable and executable inside the view.
    pub launcher: PathBuf,
    /// Allow the host's network. Otherwise only loopback.
    pub network: bool,
    /// The one loopback port the command may connect to: the host's filtering proxy. No other port of
    /// the loopback, and nothing else, is reachable.
    pub proxy_port: Option<u16>,
}

/// Where the system keeps what every command-line program needs on macOS.
const SYSTEM_READ: [&str; 6] = [
    "/usr/lib",
    "/usr/share",
    "/System",
    "/Library/Preferences/Logging",
    "/private/var/db/dyld",
    "/private/etc/ssl",
];

/// The directories of the developer tools the system's `cc`, `ld` and `xcrun` shims forward to: the
/// command-line tools, the selected Xcode's developer directory (which holds the SDK) and the link
/// that selects it. A Rust or C program cannot link without them, they hold no user data, and they are
/// found from the system's own selection (`DEVELOPER_DIR`, or the link `xcode-select` writes), not
/// guessed from a name. Only those that exist are returned.
#[must_use]
pub fn developer_directories() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut add = |path: PathBuf| {
        // `Xcode.app/Contents/Developer` is where the SDK is, but `xcrun` and `xcodebuild` load
        // their frameworks from the rest of the bundle (`Contents/SharedFrameworks`), so the whole
        // application is what the selection means.
        let bundle = path
            .ancestors()
            .find(|dir| dir.extension().is_some_and(|ext| ext == "app"))
            .map(Path::to_path_buf);
        for path in [Some(path), bundle].into_iter().flatten() {
            if path.exists() && !found.contains(&path) {
                found.push(path);
            }
        }
    };
    add(PathBuf::from("/Library/Developer/CommandLineTools"));
    add(PathBuf::from("/Library/Apple/usr"));
    if let Some(selected) = std::env::var_os("DEVELOPER_DIR") {
        add(PathBuf::from(selected));
    }
    for link in [
        "/var/db/xcode_select_link",
        "/private/var/db/xcode_select_link",
    ] {
        if let Ok(real) = std::fs::canonicalize(link) {
            add(real);
        }
    }
    found
}

/// The devices a program legitimately writes to or reads from.
const DEVICES: [&str; 5] = [
    "/dev/null",
    "/dev/zero",
    "/dev/random",
    "/dev/urandom",
    "/dev/dtracehelper",
];

/// A string in SBPL: double-quoted, `\` and `"` escaped.
fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        if matches!(ch, '\\' | '"') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

/// A path as the profile must name it: the kernel matches resolved paths, and `/tmp`, `/var` and
/// `/etc` are links into `/private`, so a rule written with the link would never match. Both forms
/// are returned (a path that does not exist resolves to itself).
fn forms(path: &Path) -> Vec<String> {
    let mut forms = vec![path.to_string_lossy().to_string()];
    if let Ok(real) = path.canonicalize() {
        let real = real.to_string_lossy().to_string();
        if !forms.contains(&real) {
            forms.push(real);
        }
    }
    forms
}

fn subpaths(out: &mut String, operation: &str, paths: &[PathBuf]) {
    for path in paths {
        for form in forms(path) {
            let _ = writeln!(out, "(allow {operation} (subpath {}))", quote(&form));
        }
    }
}

/// The profile text for `spec`.
#[must_use]
pub fn profile(spec: &Spec) -> String {
    let mut out = String::new();
    out.push_str("(version 1)\n(deny default)\n");
    // The system's own base profile for command-line tools: dyld, libSystem, the few sysctls and
    // mach services a process needs to start. Everything about *files* below is ours.
    out.push_str("(import \"bsd.sb\")\n");
    out.push_str("(allow process-fork)\n(allow process-exec)\n(allow signal (target same-sandbox))\n(allow sysctl-read)\n");
    // Path resolution reads metadata of every component. Contents stay closed.
    out.push_str("(allow file-read-metadata)\n");
    let mut system: Vec<PathBuf> = SYSTEM_READ.iter().map(PathBuf::from).collect();
    system.extend(
        ["/usr", "/bin", "/sbin"]
            .iter()
            .map(PathBuf::from)
            .filter(|path| path.exists()),
    );
    subpaths(&mut out, "file-read*", &system);
    subpaths(&mut out, "file-read*", &developer_directories());
    subpaths(&mut out, "file-read*", &spec.read_only);
    subpaths(&mut out, "file-read* file-write*", &spec.read_write);
    // `xcrun` keeps a cache in the per-user temporary directory the system names (not `TMPDIR`, which it
    // does not read) and stops with an error when it cannot create it. That is the one write outside
    // the view the profile allows, and only to a file with that tool's own name.
    out.push_str(
        "(allow file-read* file-write* (regex #\"^/private/var/folders/[^/]+/[^/]+/T/xcrun_db[^/]*$\"))\n",
    );
    // `xcrun` also checks that the Xcode license was agreed to, which is a machine-wide preference.
    // Reading that one domain and its file lets the system's own compiler shims run; no other
    // preference is readable.
    out.push_str(
        "(allow file-read* (literal \"/Library/Preferences/com.apple.dt.Xcode.plist\"))\n",
    );
    out.push_str("(allow user-preference-read (preference-domain \"com.apple.dt.Xcode\"))\n");
    for device in DEVICES {
        let _ = writeln!(
            out,
            "(allow file-read* file-write* (literal {}))",
            quote(device)
        );
    }
    for form in forms(&spec.launcher) {
        let _ = writeln!(out, "(allow file-read* (literal {}))", quote(&form));
    }
    // No network rule at all unless the host's network was granted: not even loopback. The Linux view
    // gives a command a loopback of its own; macOS has one loopback, the host's, and a command that
    // could reach it could reach every local database and dev server the user is running.
    if spec.network {
        out.push_str("(allow network*)\n");
    } else if let Some(port) = spec.proxy_port {
        // SBPL accepts only `*` or `localhost` as the host of a network filter. One outbound rule, one
        // port: the proxy, which decides which hosts the command reaches.
        let _ = writeln!(
            out,
            "(allow network-outbound (remote ip \"localhost:{port}\"))"
        );
    }
    out
}

/// What the probe is told about the world it is to test the view against.
#[derive(Clone, Debug)]
pub struct ProbeTargets {
    /// A file that exists outside every exposure.
    pub canary: PathBuf,
    /// The user's real home, which no exposure covers.
    pub real_home: PathBuf,
    /// The directory the command runs in, writable or not.
    pub workspace: PathBuf,
    /// Whether the policy allows the host's network.
    pub network: bool,
    /// A port the host is listening on at 127.0.0.1: the probe must not be able to connect to it.
    pub loopback_port: u16,
    /// The filtering proxy's port, which the probe must be able to connect to.
    pub proxy_port: Option<u16>,
}

/// The probe's answers, as `key=value` lines. Run *inside* the profile, by the launcher binary.
#[must_use]
pub fn run_probe(targets: &ProbeTargets) -> String {
    use std::io::ErrorKind;
    let answer = |result: std::io::Result<()>| match result {
        Ok(()) => "ALLOWED",
        Err(error) if error.kind() == ErrorKind::PermissionDenied => "denied",
        Err(_) => "failed",
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "seatbelt_probe_read_outside={}",
        answer(std::fs::read(&targets.canary).map(|_| ()))
    );
    let _ = writeln!(
        out,
        "seatbelt_probe_write_outside={}",
        answer(
            std::fs::OpenOptions::new()
                .append(true)
                .open(&targets.canary)
                .map(|_| ())
        )
    );
    let _ = writeln!(
        out,
        "seatbelt_probe_list_home={}",
        answer(std::fs::read_dir(&targets.real_home).map(|_| ()))
    );
    let probe_file = targets
        .workspace
        .join(format!(".aporia-probe-{}", std::process::id()));
    let write = std::fs::write(&probe_file, b"x");
    let _ = std::fs::remove_file(&probe_file);
    let _ = writeln!(
        out,
        "seatbelt_probe_workspace_write={}",
        match write {
            Ok(()) => "allowed",
            Err(error) if error.kind() == ErrorKind::PermissionDenied => "DENIED",
            Err(_) => "failed",
        }
    );
    // 192.0.2.1 is TEST-NET-1: nothing answers there, so a refused connect that returns at once with
    // "permission denied" is the profile, not the network.
    let network = if targets.network {
        "not_applicable"
    } else {
        let address = std::net::SocketAddr::from(([192, 0, 2, 1], 9));
        match std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_secs(2)) {
            Ok(_) => "REACHABLE",
            Err(error) if error.kind() == ErrorKind::PermissionDenied => "denied",
            Err(_) => "failed",
        }
    };
    let _ = writeln!(out, "seatbelt_probe_network={network}");
    let loopback = if targets.network {
        "not_applicable"
    } else {
        let address = std::net::SocketAddr::from(([127, 0, 0, 1], targets.loopback_port));
        match std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_secs(2)) {
            Ok(_) => "REACHABLE",
            Err(error) if error.kind() == ErrorKind::PermissionDenied => "denied",
            Err(_) => "failed",
        }
    };
    let _ = writeln!(out, "seatbelt_probe_loopback={loopback}");
    if let Some(port) = targets.proxy_port {
        let address = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        let reached =
            std::net::TcpStream::connect_timeout(&address, std::time::Duration::from_secs(2));
        let _ = writeln!(
            out,
            "seatbelt_probe_proxy={}",
            if reached.is_ok() {
                "reachable"
            } else {
                "DENIED"
            }
        );
    }
    let inherited = (3..256)
        .filter(|fd| std::fs::read_link(format!("/dev/fd/{fd}")).is_ok())
        .count();
    let _ = writeln!(out, "seatbelt_probe_descriptors={inherited}");
    out
}

/// What the launcher must find true of a probe's answers, or the command does not run. `writable` says whether the
/// command is to write in the workspace; when it is not, a workspace that can be written refuses it as well.
pub fn verify(
    answers: &[(String, String)],
    network: bool,
    proxy: bool,
    writable: bool,
) -> Result<(), String> {
    let get = |name: &str| {
        answers
            .iter()
            .find(|(key, _)| key == name)
            .map_or("", |(_, value)| value.as_str())
    };
    for (key, expected, what) in [
        (
            "seatbelt_probe_read_outside",
            "denied",
            "reading a file outside the view",
        ),
        (
            "seatbelt_probe_write_outside",
            "denied",
            "writing a file outside the view",
        ),
        (
            "seatbelt_probe_list_home",
            "denied",
            "listing the real home directory",
        ),
        (
            "seatbelt_probe_workspace_write",
            if writable { "allowed" } else { "DENIED" },
            "writing in the workspace",
        ),
    ] {
        if get(key) != expected {
            return Err(format!(
                "the Seatbelt profile failed its own probe: {what} gave `{}`, not `{expected}`",
                get(key)
            ));
        }
    }
    if !network && get("seatbelt_probe_network") != "denied" {
        return Err(format!(
            "the Seatbelt profile failed its own probe: reaching a non-loopback address gave `{}`, not `denied`",
            get("seatbelt_probe_network")
        ));
    }
    if !network && get("seatbelt_probe_loopback") != "denied" {
        return Err(format!(
            "the Seatbelt profile failed its own probe: connecting to a listener on the host's loopback gave `{}`, not `denied`",
            get("seatbelt_probe_loopback")
        ));
    }
    if proxy && get("seatbelt_probe_proxy") != "reachable" {
        return Err(format!(
            "the Seatbelt profile failed its own probe: the filtering proxy's port gave `{}`, not `reachable`",
            get("seatbelt_probe_proxy")
        ));
    }
    if get("seatbelt_probe_descriptors") != "0" {
        return Err(format!(
            "{} descriptors inherited from the host were still open under the profile",
            get("seatbelt_probe_descriptors")
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> Spec {
        Spec {
            read_only: vec![PathBuf::from("/opt/toolchain")],
            read_write: vec![PathBuf::from("/work/space \"odd\"")],
            launcher: PathBuf::from("/opt/aporia"),
            network: false,
            proxy_port: None,
        }
    }

    #[test]
    fn a_filtered_profile_allows_one_outbound_loopback_port_and_no_other_network_rule() {
        let mut filtered = spec();
        filtered.proxy_port = Some(51_234);
        let text = profile(&filtered);
        assert!(
            text.contains("(allow network-outbound (remote ip \"localhost:51234\"))"),
            "{text}"
        );
        // Exactly one network rule, and not the whole-network one.
        assert_eq!(text.matches("(allow network").count(), 1, "{text}");
        assert!(!text.contains("(allow network*)"), "{text}");
        assert!(
            !profile(&spec()).contains("network"),
            "an unfiltered profile has no network rule"
        );
        // The whole network wins over a port: a grant of everything is not narrowed by a leftover port.
        let mut both = filtered;
        both.network = true;
        assert!(profile(&both).contains("(allow network*)"));
        assert!(!profile(&both).contains("localhost"));
    }

    #[test]
    fn the_probe_must_find_the_proxy_reachable_when_there_is_one() {
        let mut good: Vec<(String, String)> = [
            ("seatbelt_probe_read_outside", "denied"),
            ("seatbelt_probe_write_outside", "denied"),
            ("seatbelt_probe_list_home", "denied"),
            ("seatbelt_probe_workspace_write", "allowed"),
            ("seatbelt_probe_network", "denied"),
            ("seatbelt_probe_loopback", "denied"),
            ("seatbelt_probe_descriptors", "0"),
            ("seatbelt_probe_proxy", "reachable"),
        ]
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
        assert!(verify(&good, false, true, true).is_ok());
        for bad in ["DENIED", "failed", ""] {
            good.retain(|(key, _)| key != "seatbelt_probe_proxy");
            good.push(("seatbelt_probe_proxy".to_string(), bad.to_string()));
            assert!(verify(&good, false, true, true).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_profile_denies_by_default_and_names_only_what_the_policy_exposed() {
        let text = profile(&spec());
        assert!(text.starts_with("(version 1)\n(deny default)\n"));
        assert!(text.contains("(allow file-read* (subpath \"/opt/toolchain\"))"));
        assert!(
            text.contains("(allow file-read* file-write* (subpath \"/work/space \\\"odd\\\"\"))")
        );
        // Nothing under a home directory, and no blanket read or write, is ever granted.
        assert!(!text.contains("(allow file-read*)"), "{text}");
        assert!(!text.contains("(allow file-write*)"), "{text}");
        assert!(!text.contains("/Users"), "{text}");
        // No network rule at all, not even loopback, unless the network was granted.
        assert!(!text.contains("network"), "{text}");
    }

    #[test]
    fn a_network_grant_is_the_only_way_to_a_blanket_network_rule() {
        let granted = profile(&Spec {
            network: true,
            ..spec()
        });
        assert!(granted.contains("(allow network*)\n"));
    }

    #[test]
    fn a_quote_in_a_path_cannot_close_the_string_and_add_a_rule() {
        let evil = Spec {
            read_only: vec![PathBuf::from("/x\") (allow file-write* (subpath \"/")],
            ..spec()
        };
        let text = profile(&evil);
        assert!(
            !text.contains("(allow file-write* (subpath \"/\"))"),
            "{text}"
        );
        assert!(text.contains("\\\") (allow file-write*"), "{text}");
    }

    #[test]
    fn a_probe_that_found_a_hole_refuses_the_command() {
        let good: Vec<(String, String)> = [
            ("seatbelt_probe_read_outside", "denied"),
            ("seatbelt_probe_write_outside", "denied"),
            ("seatbelt_probe_list_home", "denied"),
            ("seatbelt_probe_workspace_write", "allowed"),
            ("seatbelt_probe_network", "denied"),
            ("seatbelt_probe_loopback", "denied"),
            ("seatbelt_probe_descriptors", "0"),
        ]
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect();
        assert!(verify(&good, false, false, true).is_ok());
        // A workspace that was to be read-only and can be written is a hole too.
        assert!(verify(&good, false, false, false).is_err());
        let sealed: Vec<(String, String)> = good
            .iter()
            .map(|(key, value)| (key.clone(), value.replace("allowed", "DENIED")))
            .collect();
        assert!(verify(&sealed, false, false, false).is_ok());
        for (key, bad) in [
            ("seatbelt_probe_read_outside", "ALLOWED"),
            ("seatbelt_probe_list_home", "failed"),
            ("seatbelt_probe_workspace_write", "DENIED"),
            ("seatbelt_probe_network", "REACHABLE"),
            ("seatbelt_probe_loopback", "REACHABLE"),
            ("seatbelt_probe_descriptors", "2"),
        ] {
            let mut answers = good.clone();
            for entry in &mut answers {
                if entry.0 == key {
                    entry.1 = bad.to_string();
                }
            }
            assert!(verify(&answers, false, false, true).is_err(), "{key}={bad}");
        }
        // A granted network is not probed for denial.
        let mut granted = good;
        for entry in &mut granted {
            if entry.0 == "seatbelt_probe_network" || entry.0 == "seatbelt_probe_loopback" {
                entry.1 = "not_applicable".to_string();
            }
        }
        assert!(verify(&granted, true, false, true).is_ok());
    }
}
