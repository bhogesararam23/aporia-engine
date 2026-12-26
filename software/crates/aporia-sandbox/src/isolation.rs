//! What a command is allowed to see and reach, what was asked, and what was measured.
//!
//! Resource limits (see [`crate::limits`]) bound how much a command can consume. They are not
//! isolation: a command inside them can still read `~/.ssh` and open a socket. This module is the
//! other half. An [`IsolationPolicy`] names the one writable tree (the workspace), the read-only
//! inputs a toolchain needs, a private home and a private temporary directory, and whether the
//! network is reachable. On Linux the `aporia` launcher builds exactly that view out of namespaces
//! (the Linux-only `jail` module); everywhere else, and wherever the kernel refuses, the policy cannot be
//! enforced, and what happens then is a decision the caller states in [`IsolationMode`]:
//!
//! * [`IsolationMode::Enforce`] fails closed. The command does not run.
//! * [`IsolationMode::AllowDegraded`] runs it with resource limits only, and every outcome says,
//!   in its [`IsolationReport`], that nothing was isolated and why.
//!
//! There is no third behaviour. A command is never run unisolated under a report that says
//! otherwise, and a report never lists a protection the launcher did not measure for itself.

use crate::protection::{self, Protection, ProtectionState};
use aporia_store::Json;
use std::path::{Path, PathBuf};

/// Where the private home appears inside the isolated view.
pub const SANDBOX_HOME: &str = "/home/aporia";

/// Where the private temporary directory appears inside the isolated view.
pub const SANDBOX_TMP: &str = "/tmp";

/// Default size of the private temporary directory, which is memory-backed.
pub const DEFAULT_TMP_BYTES: u64 = 256 * 1024 * 1024;

/// What to do when the isolation asked for cannot be enforced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationMode {
    /// Refuse to run the command. The default for every caller that has not been told otherwise.
    Enforce,
    /// Run it with resource limits only, and say so in the report. Only ever chosen by a person.
    AllowDegraded,
}

impl IsolationMode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enforce => "enforce",
            Self::AllowDegraded => "allow_degraded",
        }
    }
}

/// Whether a command may use the network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkAccess {
    /// The command gets an empty network namespace: no route, no device but its own loopback.
    Denied,
    /// The command shares the host's network. A recorded, explicit grant.
    Allowed,
}

impl NetworkAccess {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Denied => "denied",
            Self::Allowed => "allowed",
        }
    }
}

/// The view a command is to get.
#[derive(Clone, Debug)]
pub struct IsolationPolicy {
    pub mode: IsolationMode,
    pub network: NetworkAccess,
    /// A grant narrower than the host's network: only these hosts, reached through a filtering proxy
    /// (see `netproxy.rs`). It is `Some` only together with [`NetworkAccess::Denied`]: the view's
    /// network namespace stays empty and the proxy is the one way out of it. Linux only; elsewhere a
    /// policy that has one is refused.
    pub network_filter: Option<crate::netfilter::NetworkFilter>,
    /// Paths visible read-only, at the same absolute path as on the host: system directories, the
    /// toolchain, a dependency cache the person exposed.
    pub read_only: Vec<PathBuf>,
    /// Paths visible read-write at the same absolute path. The workspace, and nothing else.
    pub read_write: Vec<PathBuf>,
    /// A host directory that appears as the command's home ([`SANDBOX_HOME`]). It persists between
    /// commands. `None` gives each command an empty one.
    pub home: Option<PathBuf>,
    /// A host directory the launcher may build the new root in and write its report to. It is never
    /// visible to the command.
    pub scratch: PathBuf,
    /// Bytes of private temporary space ([`SANDBOX_TMP`]), memory-backed.
    pub tmp_bytes: u64,
    /// Variables that only mean something inside the view (`RUSTUP_HOME` pointing at an exposed
    /// toolchain). They are set on the command after the inherited environment is built.
    pub env: Vec<(String, String)>,
    /// Refuse to run the command if this kernel or architecture cannot apply the Landlock ruleset
    /// or the seccomp filter. Off by default: the view is enforced either way, and a layer the
    /// kernel lacks is listed in [`IsolationReport::not_enforced`] instead of hidden.
    pub require_hardening: bool,
    /// Use at most this Landlock ABI (`Some(0)`: none). A diagnostic for measuring what an older
    /// kernel would enforce; it can only weaken the ruleset, so it is never set by the agent, and
    /// the report names it (`landlock_abi_cap`) whenever it is.
    pub landlock_abi_cap: Option<u32>,
    /// `Denylist` (the default) refuses a named list of calls; `Allowlist` refuses every call not
    /// named as one an ordinary build, test or script uses, with `ENOSYS`.
    pub seccomp: SeccompProfile,
}

/// Which system-call filter a command gets (see `aporia_hardening::seccomp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeccompProfile {
    Denylist,
    Allowlist,
}

impl SeccompProfile {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Denylist => "denylist",
            Self::Allowlist => "allowlist",
        }
    }

    /// Read a profile from its name.
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "denylist" => Ok(Self::Denylist),
            "allowlist" => Ok(Self::Allowlist),
            other => Err(format!(
                "unknown seccomp profile `{other}` (denylist or allowlist)"
            )),
        }
    }
}

impl IsolationPolicy {
    /// A policy with nothing exposed: a command under it can run only what is inside its own view.
    #[must_use]
    pub fn new(scratch: PathBuf) -> Self {
        Self {
            mode: IsolationMode::Enforce,
            network: NetworkAccess::Denied,
            network_filter: None,
            read_only: Vec::new(),
            read_write: Vec::new(),
            home: None,
            scratch,
            tmp_bytes: DEFAULT_TMP_BYTES,
            env: Vec::new(),
            require_hardening: false,
            landlock_abi_cap: None,
            seccomp: SeccompProfile::Denylist,
        }
    }

    /// Use the default-deny system-call filter instead of the denylist.
    #[must_use]
    pub fn with_seccomp(mut self, profile: SeccompProfile) -> Self {
        self.seccomp = profile;
        self
    }

    /// Emulate a kernel with at most Landlock ABI `cap` (0: no Landlock).
    #[must_use]
    pub fn with_landlock_abi_cap(mut self, cap: u32) -> Self {
        self.landlock_abi_cap = Some(cap);
        self
    }

    /// Refuse to run a command unless both kernel layers (Landlock and seccomp) were applied.
    #[must_use]
    pub fn require_hardening(mut self) -> Self {
        self.require_hardening = true;
        self
    }

    #[must_use]
    pub fn with_mode(mut self, mode: IsolationMode) -> Self {
        self.mode = mode;
        self
    }

    #[must_use]
    pub fn with_network(mut self, network: NetworkAccess) -> Self {
        self.network = network;
        self
    }

    /// Let the command reach only these hosts, through a filtering proxy. This replaces any grant of
    /// the host's whole network: the two cannot both be true.
    #[must_use]
    pub fn with_network_filter(mut self, filter: crate::netfilter::NetworkFilter) -> Self {
        self.network = NetworkAccess::Denied;
        self.network_filter = Some(filter);
        self
    }

    /// Whether a command may write in `directory`. The self-tests of the macOS and the Windows view hold the
    /// system to this answer, in both directions.
    #[must_use]
    pub fn can_write(&self, directory: &Path) -> bool {
        // One directory may be written in several ways (`/tmp` and `/private/tmp`).
        let real = |path: &Path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let directory = real(directory);
        self.read_write
            .iter()
            .any(|path| directory.starts_with(real(path)))
    }

    #[must_use]
    pub fn expose_read_only(mut self, path: &Path) -> Self {
        self.read_only.push(path.to_path_buf());
        self
    }

    #[must_use]
    pub fn expose_read_write(mut self, path: &Path) -> Self {
        self.read_write.push(path.to_path_buf());
        self
    }

    #[must_use]
    pub fn with_home(mut self, home: &Path) -> Self {
        self.home = Some(home.to_path_buf());
        self
    }

    #[must_use]
    pub fn with_env(mut self, name: &str, value: &str) -> Self {
        self.env.push((name.to_string(), value.to_string()));
        self
    }

    /// The policy as the record keeps it: what was asked, never a claim about what happened.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let paths = |list: &[PathBuf]| {
            Json::Arr(
                list.iter()
                    .map(|path| Json::text(path.to_string_lossy().to_string()))
                    .collect(),
            )
        };
        let mut fields = vec![
            ("mode", Json::text(self.mode.as_str())),
            ("network", Json::text(self.network.as_str())),
            ("read_only", paths(&self.read_only)),
            ("read_write", paths(&self.read_write)),
            ("private_home", Json::Bool(true)),
            ("tmp_bytes", Json::count(self.tmp_bytes)),
        ];
        // Only when there is a filter, so a record of a policy without one is what it always was.
        if let Some(filter) = &self.network_filter {
            fields.push((
                "network_hosts",
                Json::Arr(filter.describe().iter().map(Json::text).collect()),
            ));
            if filter.allow_private_addresses {
                fields.push(("network_private_addresses", Json::Bool(true)));
            }
            if let Some(via) = &filter.upstream {
                fields.push(("network_via", Json::text(via.address())));
            }
        }
        Json::object(fields)
    }
}

/// How much of the policy the command ran under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationLevel {
    /// The launcher built the view, checked it from inside, and only then started the command.
    Enforced,
    /// Isolation was asked for, could not be enforced, and a person had allowed the command to run
    /// anyway. The command had the user's files and the host network.
    Degraded,
    /// No isolation was requested for this command. It ran with whatever its caller gave it.
    NotRequested,
    /// Isolation was required and could not be enforced, so the command was not run (or, if the
    /// launcher ended first, nothing is claimed about it).
    Refused,
}

impl IsolationLevel {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enforced => "enforced",
            Self::Degraded => "degraded",
            Self::NotRequested => "not_requested",
            Self::Refused => "refused",
        }
    }
}

/// What the sandbox can say about the isolation of one command afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsolationReport {
    pub level: IsolationLevel,
    /// Facts the launcher read from inside the finished view, just before it started the command:
    /// `network_interfaces=lo`, `capabilities_effective=0000000000000000`, `no_new_privs=1`, ...
    /// Empty unless the level is [`IsolationLevel::Enforced`].
    pub measured: Vec<(String, String)>,
    /// What this isolation does not provide, or why it was not provided at all. Never empty: even a
    /// fully enforced view has limits worth naming.
    pub not_enforced: Vec<String>,
    /// Each protection and whether it was enforced, unsupported by this machine, degraded by a
    /// person's permission, or refused (see [`crate::protection`]). Empty only for a command that was
    /// never asked to be isolated.
    pub protections: Vec<Protection>,
}

impl IsolationReport {
    /// A command that was never asked to be isolated.
    #[must_use]
    pub fn not_requested() -> Self {
        Self {
            level: IsolationLevel::NotRequested,
            measured: Vec::new(),
            protections: Vec::new(),
            not_enforced: vec![
                "no isolation was requested: the command could read what the user can read and use the network".to_string(),
            ],
        }
    }

    /// A command that was not run, or about whose view nothing can be said, and why.
    #[must_use]
    pub fn refused(reason: &str) -> Self {
        Self {
            level: IsolationLevel::Refused,
            measured: Vec::new(),
            protections: protection::all(ProtectionState::Refused, reason),
            not_enforced: vec![reason.to_string()],
        }
    }

    /// A command that was meant to be isolated and was run without it, by permission.
    #[must_use]
    pub fn degraded(reason: &str) -> Self {
        Self {
            level: IsolationLevel::Degraded,
            measured: Vec::new(),
            protections: protection::all(ProtectionState::Degraded, reason),
            not_enforced: vec![format!(
                "filesystem, network, process and environment isolation were NOT enforced ({reason}); the command could read what the user can read and use the network"
            )],
        }
    }

    /// A measured, enforced view. `network` is what the policy granted.
    #[must_use]
    pub fn enforced(measured: Vec<(String, String)>, network: NetworkAccess) -> Self {
        let fact = |name: &str| {
            measured
                .iter()
                .find(|(key, _)| key == name)
                .map_or("", |(_, value)| value.as_str())
        };
        if fact("platform") == "macos" {
            return Self::enforced_macos(measured, network);
        }
        if fact("platform") == "windows" {
            return Self::enforced_windows(measured, network);
        }
        let mut not_enforced = Vec::new();
        // What the kernel layers did, stated from what the launcher measured and nothing else.
        if fact("seccomp_status") == "enforced" && fact("seccomp_profile") == "allowlist" {
            not_enforced.push(format!(
                "the system-call filter is a default-deny allowlist of {} calls: every other call answers ENOSYS, but the calls it allows (`ioctl`, `socket`, `mmap`, `futex`, ...) still reach their kernel code, so a vulnerability in one of those is a possible escape",
                fact("seccomp_named")
            ));
        } else if fact("seccomp_status") == "enforced" {
            not_enforced.push(format!(
                "the system-call filter is a denylist of {} calls (mounting, namespaces, bpf, io_uring, keyrings, module loading, cross-process memory, ...), not an allowlist: every call it does not name, `ptrace` and the socket interface among them, reaches the kernel, so a vulnerability in one of those is a possible escape",
                fact("seccomp_denied")
            ));
        } else {
            not_enforced.push(format!(
                "no system-call filter (seccomp): {}; the whole kernel interface an unprivileged process can reach is reachable, so a kernel vulnerability is a possible escape",
                match fact("seccomp_status") {
                    "" => "the launcher did not report one",
                    other => other,
                }
            ));
        }
        if fact("landlock_status") == "enforced" {
            if !fact("landlock_scopes").contains("abstract_unix_socket") {
                not_enforced.push(format!(
                    "this kernel's Landlock (ABI {}) cannot scope abstract Unix sockets or signals (that needs ABI 6): with the host's network granted, an abstract socket a host process listens on is reachable",
                    fact("landlock_abi")
                ));
            }
        } else {
            not_enforced.push(format!(
                "no Landlock ruleset: {}; the mount view is the only filesystem boundary",
                match fact("landlock_status") {
                    "" => "the launcher did not report one",
                    other => other,
                }
            ));
        }
        not_enforced.extend([
            if fact("cgroup_status") == "enforced" {
                "memory and task counts are limited for the whole process tree by a cgroup; CPU time is still limited per process (a cgroup has no CPU-time limit)".to_string()
            } else {
                format!(
                    "CPU time and memory are limited per process, not per process tree (no cgroup: {})",
                    match fact("cgroup_status") {
                        "" => "none was reported",
                        other => other.trim_start_matches("unsupported: "),
                    }
                )
            },
            "everything under a read-only exposure is readable, including the toolchain's own files".to_string(),
            "the workspace and the private home are writable, and what a command writes there persists for the commands after it".to_string(),
        ]);
        match network {
            NetworkAccess::Denied if !fact("net_filter_hosts").is_empty() => {
                let via = if fact("net_filter_via").is_empty() {
                    String::new()
                } else {
                    format!(
                        "; the host reaches the internet through its own proxy {}, which resolves the names, so whether a name resolves to a private address is that proxy's check and not this one's",
                        fact("net_filter_via")
                    )
                };
                let private = if fact("net_filter_private_addresses").is_empty() {
                    ""
                } else {
                    "; names that resolve to loopback and private addresses were ALLOWED by the policy"
                };
                not_enforced.push(format!(
                    "network filtered to {}: the view's network namespace is empty and the one way out is a host proxy that judges the name in a CONNECT request, so a program that ignores HTTPS_PROXY has no network at all; the proxy cannot see inside the tunnel, so what the command sends to an allowed host is not inspected, and an allowed host that relays for others is a way out{via}{private}",
                    fact("net_filter_hosts"),
                ));
            }
            NetworkAccess::Denied => not_enforced.push(
                "network denied by an empty network namespace; a path through an already-open descriptor or a shared filesystem socket is outside what this blocks (none is exposed)".to_string(),
            ),
            NetworkAccess::Allowed => not_enforced.push(
                "the network is the host's, by an explicit grant: the command can reach anything the host can, and anything it can read it can send".to_string(),
            ),
        }
        let protections =
            protection::from_measured(&measured, matches!(network, NetworkAccess::Allowed));
        Self {
            level: IsolationLevel::Enforced,
            measured,
            not_enforced,
            protections,
        }
    }

    /// The Windows view, judged by what its probe measured from inside the `AppContainer`.
    fn enforced_windows(measured: Vec<(String, String)>, network: NetworkAccess) -> Self {
        let mut not_enforced = vec![
            "the filesystem boundary is the container's package SID against ordinary DACLs: the names and attributes of files outside the view can still be read where an ancestor's DACL lets `ALL APPLICATION PACKAGES` or the traverse privilege through, only their contents and the ability to write are refused (what the probe measured is what is claimed)".to_string(),
            "access is granted by editing the host's DACLs for the container's SID while the command runs, and revoked when it ends; a host process killed in between leaves an access entry for a container profile that no longer exists".to_string(),
            "the kernel, the registry's world-readable keys and the `ALL APPLICATION PACKAGES` parts of the system directories are shared with the host: this is not a virtual machine or a separate kernel".to_string(),
            "there is no system-call filter and no private root, home or temporary directory mount: the view's HOME, USERPROFILE and TEMP are host directories the container was granted".to_string(),
            "CPU time, memory and process count are limited for the whole tree by a job object, not per process".to_string(),
        ];
        match network {
            NetworkAccess::Denied => not_enforced.push(
                "network: the container holds no network capability, so it has no network at all, loopback included (a project test that starts its own local server will fail here until --allow-network is given)".to_string(),
            ),
            NetworkAccess::Allowed => not_enforced.push(
                "the network is the host's, by an explicit grant of the internetClient capability: the command can reach anything the host can except the host's own loopback, and anything it can read it can send".to_string(),
            ),
        }
        let protections =
            protection::from_measured(&measured, matches!(network, NetworkAccess::Allowed));
        Self {
            level: IsolationLevel::Enforced,
            measured,
            not_enforced,
            protections,
        }
    }

    /// The macOS view, judged by what its probe measured under the Seatbelt profile.
    fn enforced_macos(measured: Vec<(String, String)>, network: NetworkAccess) -> Self {
        let fact = |name: &str| {
            measured
                .iter()
                .find(|(key, _)| key == name)
                .map_or("", |(_, value)| value.as_str())
        };
        let mut not_enforced = vec![
            "the filesystem boundary is a Seatbelt profile applied by `sandbox-exec`, which Apple has deprecated: the names and sizes of files outside the view can still be read (path resolution needs it), only their contents and the ability to write are refused".to_string(),
            "there is no PID namespace: a descendant that leaves the command's process group is not ended with it".to_string(),
            "there is no private root, home or temporary directory mount: the command sees the host's paths for what the profile allows, and the view's HOME and TMPDIR are host directories".to_string(),
            "CPU time and memory are limited per process, not per process tree (no cgroup)".to_string(),
            "there is no system-call filter".to_string(),
        ];
        match network {
            NetworkAccess::Denied if !fact("net_filter_hosts").is_empty() => {
                not_enforced.push(format!(
                    "network filtered to {}: the profile allows one outbound connection target, the host's filtering proxy on a loopback port, and nothing else; that proxy judges the name in a CONNECT request, cannot see inside the tunnel, and listens where any process on the host can reach it (it is judged by the same allow-list); a program that ignores HTTPS_PROXY has no network. Names are resolved by the proxy, so the program has no resolver{}",
                    fact("net_filter_hosts"),
                    if fact("net_filter_private_addresses").is_empty() {
                        ""
                    } else {
                        "; names that resolve to loopback and private addresses were ALLOWED by the policy"
                    }
                ));
            }
            NetworkAccess::Denied => not_enforced.push(
                "network: the profile has no network rule, not even loopback (a command that could reach the host's loopback could reach every local database and dev server); a project test that starts its own local server will fail here until --allow-network is given".to_string(),
            ),
            NetworkAccess::Allowed => not_enforced.push(
                "the network is the host's, by an explicit grant".to_string(),
            ),
        }
        let protections =
            protection::from_measured(&measured, matches!(network, NetworkAccess::Allowed));
        Self {
            level: IsolationLevel::Enforced,
            measured,
            not_enforced,
            protections,
        }
    }

    /// Look up one measured fact.
    #[must_use]
    pub fn fact(&self, name: &str) -> Option<&str> {
        self.measured
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("level", Json::text(self.level.as_str())),
            (
                "measured",
                Json::object(
                    self.measured
                        .iter()
                        .map(|(key, value)| (key.as_str(), Json::text(value)))
                        .collect(),
                ),
            ),
            (
                "not_enforced",
                Json::Arr(self.not_enforced.iter().map(Json::text).collect()),
            ),
            (
                "protections",
                Json::Arr(self.protections.iter().map(Protection::to_json).collect()),
            ),
        ])
    }

    /// One line for a person, and for the text the journal keeps.
    #[must_use]
    pub fn describe(&self) -> String {
        match self.level {
            IsolationLevel::Enforced if self.fact("platform").is_some_and(|p| p != "linux") => {
                let platform = self.fact("platform").unwrap_or("?");
                format!(
                    "isolation enforced ({}{}; protections: {})",
                    match platform {
                        "windows" => "AppContainer; filesystem and network measured from inside",
                        "macos" => "Seatbelt; filesystem and network measured from inside",
                        other => other,
                    },
                    match self.fact("net_filter_hosts") {
                        Some(hosts) if !hosts.is_empty() => format!(
                            "; network filtered to {} ({} allowed, {} denied)",
                            hosts.replace(',', ", "),
                            self.fact("net_filter_allowed").unwrap_or("0"),
                            self.fact("net_filter_denied").unwrap_or("0"),
                        ),
                        _ => String::new(),
                    },
                    protection::summary(&self.protections)
                )
            }
            IsolationLevel::Enforced => {
                format!(
                    "isolation enforced (private root; network {}; {} mounts; {}; {}; {})",
                    match self.fact("network_interfaces") {
                        Some("lo")
                            if self.fact("net_filter_hosts").is_some_and(|h| !h.is_empty()) =>
                            format!(
                                "filtered to {} ({} allowed, {} denied)",
                                self.fact("net_filter_hosts")
                                    .unwrap_or("?")
                                    .replace(',', ", "),
                                self.fact("net_filter_allowed").unwrap_or("0"),
                                self.fact("net_filter_denied").unwrap_or("0"),
                            ),
                        Some("lo") => "denied".to_string(),
                        Some(other) => format!("INTERFACES {other}"),
                        None => "unknown".to_string(),
                    },
                    self.fact("mounts").unwrap_or("?"),
                    match self.fact("no_new_privs") {
                        Some("1") => "no new privileges",
                        _ => "privileges NOT locked",
                    },
                    match self.fact("seccomp_status") {
                        Some("enforced") => "seccomp denylist".to_string(),
                        _ => "NO seccomp".to_string(),
                    },
                    match (self.fact("landlock_status"), self.fact("landlock_abi")) {
                        (Some("enforced"), Some(abi)) => format!("landlock abi {abi}"),
                        _ => "NO landlock".to_string(),
                    },
                ) + &format!("; protections: {}", protection::summary(&self.protections))
            }
            IsolationLevel::Degraded => format!(
                "isolation DEGRADED by permission: {}",
                self.not_enforced.first().map_or("", String::as_str)
            ),
            IsolationLevel::NotRequested => "no isolation requested".to_string(),
            IsolationLevel::Refused => format!(
                "isolation REFUSED: {}",
                self.not_enforced.first().map_or("", String::as_str)
            ),
        }
    }
}

/// Directories where people keep the credentials the view exists to hide.
const CREDENTIAL_DIRS: [&str; 14] = [
    ".ssh",
    ".aws",
    ".gnupg",
    ".kube",
    ".docker",
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".git-credentials",
    ".azure",
    "gcloud",
    ".gh",
    ".password-store",
    ".config/gh",
];

/// Whether a path may be offered to a command as an exposure at all. The person asked for it by
/// name, so this is a guard against a mistake, not a policy against a decision: the filesystem
/// root and the whole home directory would make the rest of the view pointless, and the
/// directories below are where people keep the credentials the view exists to hide.
pub fn check_exposure(path: &Path, home: Option<&Path>) -> Result<(), String> {
    if !path.is_absolute() {
        return Err(format!("`{}` is not an absolute path", path.display()));
    }
    if path.components().count() <= 1 {
        return Err("the filesystem root cannot be exposed".to_string());
    }
    if let Some(home) = home
        && home.starts_with(path)
    {
        return Err(format!(
            "`{}` holds the whole home directory; name the directory a tool needs instead",
            path.display()
        ));
    }
    let text = path.to_string_lossy().replace('\\', "/");
    let wrapped = format!("{}/", text.trim_end_matches('/'));
    for name in CREDENTIAL_DIRS {
        if wrapped.contains(&format!("/{name}/")) {
            return Err(format!(
                "`{}` is inside `{name}`, which holds credentials; it is never exposed to a command",
                path.display()
            ));
        }
    }
    // The credentials file cargo and a registry login leave next to the toolchain.
    if wrapped.contains("/.cargo/credentials") {
        return Err(format!(
            "`{}` is a registry credential file and is never exposed",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unix paths: the view they describe exists only where such paths do.
    #[cfg(unix)]
    #[test]
    fn exposures_refuse_the_root_the_home_and_credential_directories() {
        let home = Path::new("/home/ada");
        assert!(check_exposure(Path::new("/"), Some(home)).is_err());
        assert!(check_exposure(home, Some(home)).is_err());
        assert!(check_exposure(Path::new("/home"), Some(home)).is_err());
        assert!(check_exposure(Path::new("/home/ada/.ssh"), Some(home)).is_err());
        assert!(check_exposure(Path::new("/home/ada/.aws/config"), Some(home)).is_err());
        assert!(
            check_exposure(Path::new("/home/ada/.cargo/credentials.toml"), Some(home)).is_err()
        );
        assert!(check_exposure(Path::new("relative/dir"), Some(home)).is_err());
        assert!(check_exposure(Path::new("/home/ada/.cargo/registry"), Some(home)).is_ok());
        assert!(check_exposure(Path::new("/opt/node22"), Some(home)).is_ok());
        // A name that merely contains a credential word is not a credential directory.
        assert!(check_exposure(Path::new("/home/ada/ssh-notes"), Some(home)).is_ok());
    }

    #[test]
    fn a_degraded_or_unrequested_report_never_lists_a_measurement() {
        let degraded = IsolationReport::degraded("user namespaces are disabled");
        assert_eq!(degraded.level, IsolationLevel::Degraded);
        assert!(degraded.measured.is_empty());
        assert!(degraded.describe().contains("DEGRADED"));
        assert!(
            IsolationReport::not_requested()
                .describe()
                .contains("no isolation")
        );
    }

    #[test]
    fn an_enforced_report_always_names_what_it_does_not_cover() {
        let report = IsolationReport::enforced(
            vec![("network_interfaces".to_string(), "lo".to_string())],
            NetworkAccess::Denied,
        );
        // Nothing measured, nothing claimed: both kernel layers are listed as absent.
        assert!(
            report
                .not_enforced
                .iter()
                .any(|gap| gap.contains("no system-call filter"))
        );
        assert!(
            report
                .not_enforced
                .iter()
                .any(|gap| gap.contains("no Landlock"))
        );
        assert!(report.describe().contains("network denied"));
        assert!(report.describe().contains("NO seccomp"));
        // What was measured is what is claimed, and the denylist's own limit is still named.
        let hardened = IsolationReport::enforced(
            vec![
                ("seccomp_status".to_string(), "enforced".to_string()),
                ("seccomp_denied".to_string(), "47".to_string()),
                ("landlock_status".to_string(), "enforced".to_string()),
                ("landlock_abi".to_string(), "7".to_string()),
                (
                    "landlock_scopes".to_string(),
                    "abstract_unix_socket,signal".to_string(),
                ),
            ],
            NetworkAccess::Denied,
        );
        assert!(
            hardened
                .not_enforced
                .iter()
                .any(|gap| gap.contains("denylist of 47 calls"))
        );
        assert!(
            !hardened
                .not_enforced
                .iter()
                .any(|gap| gap.contains("no Landlock") || gap.contains("cannot scope"))
        );
        assert!(hardened.describe().contains("seccomp denylist"));
        assert!(hardened.describe().contains("landlock abi 7"));
        let older = IsolationReport::enforced(
            vec![
                ("landlock_status".to_string(), "enforced".to_string()),
                ("landlock_abi".to_string(), "4".to_string()),
                ("landlock_scopes".to_string(), String::new()),
            ],
            NetworkAccess::Allowed,
        );
        assert!(older.not_enforced.iter().any(|gap| gap.contains("ABI 4")));
        let allowed = IsolationReport::enforced(Vec::new(), NetworkAccess::Allowed);
        assert!(
            allowed
                .not_enforced
                .iter()
                .any(|gap| gap.contains("host's"))
        );
    }
}
