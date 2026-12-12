//! The two kernel layers applied last, by the launcher's second stage: a Landlock ruleset and a
//! seccomp filter. The mount view says what exists; these say what the process may do about it, and
//! they are enforced by the kernel on every access, not by what a mount table happens to contain.
//!
//! Both are best-effort *by capability* and strict *by outcome*:
//!
//! - A kernel or architecture that does not have the mechanism ([`Error::Unsupported`]) is recorded as
//!   `…_status=unsupported: <why>` in the report, and the host's report lists it among what is not
//!   enforced. The command still runs, because the view around it is still enforced and the gap is
//!   stated, not hidden. A caller that must have the layer says so with `--require-hardening`.
//! - A mechanism the kernel has but that fails to apply ([`Error::Failed`]) refuses the command.
//! - Whatever was applied is **measured afterwards from inside**: the kernel's own seccomp counters, a
//!   listing of `/` that must now be refused, and (where the ABI has it) a connection to an abstract
//!   socket created before the restriction that must now be refused. The numbers go in the report.
//!
//! The `unsafe` these need lives in `aporia-hardening`, not here: this crate still forbids it.

use crate::jail::{DEVICES, ETC_FILES, IsolationArgs};
use aporia_hardening::landlock::{self, Grant, Rules};
use aporia_hardening::{Error, seccomp};
use std::io::Read;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener, UnixStream};
use std::path::Path;

/// What was applied, and what the kernel said about it, as report facts.
pub(crate) struct Hardening {
    pub facts: Vec<(String, String)>,
}

/// The Landlock ruleset the view implies: the same paths the mounts expose, with the same access.
/// Everything not named is unreachable, including the directories *above* the exposures, which stay
/// traversable but can no longer be listed.
fn rules(isolation: &IsolationArgs) -> Rules {
    let mut rules = Rules::new();
    for path in &isolation.read_only {
        rules = rules.allow(path, Grant::ReadOnly);
    }
    for path in &isolation.read_write {
        rules = rules.allow(path, Grant::ReadWrite);
    }
    for file in ETC_FILES {
        rules = rules.allow(Path::new(file), Grant::ReadOnly);
    }
    if !isolation.network_denied {
        for file in ["/etc/resolv.conf", "/etc/hosts"] {
            rules = rules.allow(Path::new(file), Grant::ReadOnly);
        }
    }
    // `/dev` is read-only as a directory; each node it holds is granted what a program does with it.
    rules = rules.allow(Path::new("/dev"), Grant::ReadOnly);
    for device in DEVICES {
        rules = rules.allow(Path::new(device), Grant::Device);
    }
    rules = rules
        .allow(Path::new("/dev/shm"), Grant::ReadWrite)
        .allow(Path::new(crate::isolation::SANDBOX_TMP), Grant::ReadWrite)
        .allow(Path::new(crate::isolation::SANDBOX_HOME), Grant::ReadWrite);
    // `/proc` is the PID namespace's own: readable (a program reads its own `/proc/self`), not writable.
    rules.allow(Path::new("/proc"), Grant::ReadOnly)
}

fn fact(facts: &mut Vec<(String, String)>, key: &str, value: impl Into<String>) {
    facts.push((key.to_string(), value.into()));
}

/// An abstract Unix socket name nobody else will pick: the abstract namespace belongs to the network
/// namespace, which is the host's when the network is granted, and every launcher is its own pid 1.
fn unique_name() -> Result<String, String> {
    let mut bytes = [0_u8; 8];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .map_err(|error| format!("cannot read /dev/urandom for the probe socket name: {error}"))?;
    Ok(format!("aporia-probe-{:016x}", u64::from_le_bytes(bytes)))
}

/// A layer's outcome as the report states it: applied, or absent by `reason` (which a caller that
/// requires the layer turns into a refusal), or failed (always a refusal).
fn settle(
    outcome: Result<(), Error>,
    layer: &str,
    require: bool,
    facts: &mut Vec<(String, String)>,
) -> Result<bool, String> {
    match outcome {
        Ok(()) => Ok(true),
        Err(Error::Unsupported(reason)) if !require => {
            fact(
                facts,
                &format!("{layer}_status"),
                format!("unsupported: {reason}"),
            );
            Ok(false)
        }
        Err(Error::Unsupported(reason)) => {
            Err(format!("{layer} is required and unavailable: {reason}"))
        }
        Err(Error::Failed(reason)) => Err(format!("cannot apply {layer}: {reason}")),
    }
}

/// The probe listener exists *before* the restriction, so that it is outside the domain the
/// restriction creates. Only worth making when this kernel can scope abstract sockets.
fn probe_listener(cap: Option<u32>) -> Result<Option<(UnixListener, SocketAddr)>, String> {
    if !landlock::negotiate(cap).is_ok_and(|abi| abi >= 6) {
        return Ok(None);
    }
    let name = unique_name()?;
    let address = SocketAddr::from_abstract_name(name.as_bytes())
        .map_err(|error| format!("cannot name the probe socket: {error}"))?;
    let listener = UnixListener::bind_addr(&address)
        .map_err(|error| format!("cannot create the probe socket: {error}"))?;
    Ok(Some((listener, address)))
}

/// Restrict the filesystem, then read the result back from inside.
fn apply_landlock(
    isolation: &IsolationArgs,
    require: bool,
    facts: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let listener = probe_listener(isolation.landlock_abi_cap)?;
    if let Some(cap) = isolation.landlock_abi_cap {
        fact(facts, "landlock_abi_cap", cap.to_string());
    }
    let result = landlock::apply_capped(&rules(isolation), isolation.landlock_abi_cap);
    let applied = match &result {
        Ok(applied) => Some(applied.clone()),
        Err(_) => None,
    };
    if !settle(result.map(|_| ()), "landlock", require, facts)? {
        return Ok(());
    }
    let applied = applied.ok_or("Landlock reported success without a result")?;
    fact(facts, "landlock_status", "enforced");
    fact(facts, "landlock_abi", applied.abi.to_string());
    fact(
        facts,
        "landlock_handled_fs",
        format!("{:#06x}", applied.handled_fs),
    );
    fact(facts, "landlock_scopes", applied.scopes.join(","));
    fact(facts, "landlock_rules", applied.rules.to_string());
    fact(
        facts,
        "landlock_missing",
        applied
            .missing
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join(","),
    );
    // Measured from inside, after the restriction: `/` is an ancestor of every exposure, not one
    // itself, so listing it must be refused. This is the kernel's answer, not our rule list.
    let listing = match std::fs::read_dir("/") {
        Ok(_) => "ALLOWED",
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => "denied",
        Err(_) => "failed",
    };
    fact(facts, "landlock_probe_list_root", listing);
    // `/proc` is exposed read-only, and the PID namespace's own `/proc` is writable to its owner
    // without a ruleset (`oom_score_adj`, `comm`). Opening one for writing must now be refused.
    let proc_write = match std::fs::OpenOptions::new()
        .write(true)
        .open("/proc/self/comm")
    {
        Ok(_) => "ALLOWED",
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => "denied",
        Err(_) => "failed",
    };
    fact(facts, "landlock_probe_proc_write", proc_write);
    // The ruleset must not have taken the command's own private paths away.
    let tmp_write = {
        let path = Path::new(crate::isolation::SANDBOX_TMP).join(".aporia-probe");
        let result = std::fs::write(&path, b"x");
        let _ = std::fs::remove_file(&path);
        if result.is_ok() { "allowed" } else { "DENIED" }
    };
    fact(facts, "landlock_probe_tmp_write", tmp_write);
    let abstract_socket = match &listener {
        Some((_, address)) if applied.scopes.contains(&"abstract_unix_socket") => {
            match UnixStream::connect_addr(address) {
                Ok(_) => "REACHABLE",
                Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => "denied",
                Err(_) => "failed",
            }
        }
        _ => "not_applicable",
    };
    fact(facts, "landlock_probe_abstract_socket", abstract_socket);
    Ok(())
}

/// Install the denylist, then read the kernel's own count of what is installed.
fn apply_seccomp(
    profile: crate::isolation::SeccompProfile,
    require: bool,
    facts: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let kind = match profile {
        crate::isolation::SeccompProfile::Denylist => seccomp::Profile::Denylist,
        crate::isolation::SeccompProfile::Allowlist => seccomp::Profile::Allowlist,
    };
    let program = match seccomp::Program::for_profile(kind) {
        Ok(program) => program,
        Err(error) => return settle(Err(error), "seccomp", require, facts).map(|_| ()),
    };
    if !settle(program.apply(), "seccomp", require, facts)? {
        return Ok(());
    }
    fact(facts, "seccomp_status", "enforced");
    fact(facts, "seccomp_profile", program.profile().as_str());
    // For a denylist the number of calls refused; for an allowlist the number allowed.
    fact(facts, "seccomp_named", program.named().len().to_string());
    fact(facts, "seccomp_denied", program.named().len().to_string());
    let (mode, filters) = seccomp::installed();
    fact(facts, "seccomp_filters", filters);
    fact(facts, "seccomp_mode", mode);
    Ok(())
}

/// Apply Landlock, then seccomp. `Ok` carries what to put in the report; `Err` refuses the command.
/// `require` turns an unsupported layer into a refusal.
pub(crate) fn apply(isolation: &IsolationArgs, require: bool) -> Result<Hardening, String> {
    let mut facts = Vec::new();
    apply_landlock(isolation, require, &mut facts)?;
    apply_seccomp(isolation.seccomp, require, &mut facts)?;
    Ok(Hardening { facts })
}

/// What the launcher must find true of what [`apply`] measured, or the command does not start.
pub(crate) fn verify(measured: &[(String, String)]) -> Result<(), String> {
    let get = |name: &str| {
        measured
            .iter()
            .find(|(key, _)| key == name)
            .map_or("", |(_, value)| value.as_str())
    };
    if get("landlock_status") == "enforced" {
        if get("landlock_probe_list_root") != "denied" {
            return Err(format!(
                "Landlock reports itself enforced but listing / gave `{}`",
                get("landlock_probe_list_root")
            ));
        }
        if get("landlock_probe_proc_write") != "denied" {
            return Err(format!(
                "Landlock reports itself enforced but opening /proc/self/comm for writing gave `{}`",
                get("landlock_probe_proc_write")
            ));
        }
        if get("landlock_probe_tmp_write") != "allowed" {
            return Err(
                "the Landlock ruleset took away the command's own temporary directory".to_string(),
            );
        }
        if !matches!(
            get("landlock_probe_abstract_socket"),
            "denied" | "not_applicable"
        ) {
            return Err(format!(
                "Landlock scopes abstract sockets but connecting to one outside gave `{}`",
                get("landlock_probe_abstract_socket")
            ));
        }
    }
    if get("seccomp_status") == "enforced"
        && (get("seccomp_mode") != "2" || get("seccomp_filters").parse::<u32>().unwrap_or(0) < 1)
    {
        return Err(format!(
            "seccomp reports itself enforced but the kernel says mode {} with {} filters",
            get("seccomp_mode"),
            get("seccomp_filters")
        ));
    }
    Ok(())
}
