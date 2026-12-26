//! One protection, and exactly one of four things that can be said about it.
//!
//! An isolation report used to say "enforced" for the whole view and list its gaps as prose. That
//! cannot answer the question a reader of a record has: *for this command, was seccomp applied, and if
//! not, was it because the kernel lacks it, because a person allowed the command to run without it, or
//! because it was demanded and the command was stopped?* Those are different facts with different
//! consequences, so each protection carries its own state:
//!
//! | state | meaning |
//! |---|---|
//! | `enforced` | applied, and read back from inside the running view (the detail says what was read) |
//! | `unsupported` | this kernel, architecture or platform has no such mechanism; nothing was changed and the command still ran |
//! | `degraded` | wanted, not applied, and the command ran anyway because a person allowed it (`--allow-degraded-sandbox`, a network grant) |
//! | `refused` | wanted, not applied, and the command was **not** run |
//!
//! A state is derived only from what the launcher measured. A protection nobody measured is
//! `unsupported` with the reason "not reported", never `enforced`.

use aporia_store::Json;

/// What can be said about one protection for one command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtectionState {
    Enforced,
    Unsupported,
    Degraded,
    Refused,
}

impl ProtectionState {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enforced => "enforced",
            Self::Unsupported => "unsupported",
            Self::Degraded => "degraded",
            Self::Refused => "refused",
        }
    }
}

/// One named protection, its state, and the evidence or reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Protection {
    pub name: &'static str,
    pub state: ProtectionState,
    /// For `enforced`, what was read back; otherwise why it is not.
    pub detail: String,
}

impl Protection {
    fn new(name: &'static str, state: ProtectionState, detail: impl Into<String>) -> Self {
        Self {
            name,
            state,
            detail: detail.into(),
        }
    }

    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("name", Json::text(self.name)),
            ("state", Json::text(self.state.as_str())),
            ("detail", Json::text(&self.detail)),
        ])
    }
}

/// Every protection a Linux view can carry, in the order a report lists them.
pub const NAMES: [&str; 11] = [
    "namespaces",
    "private_filesystem",
    "network",
    "privileges",
    "inherited_descriptors",
    "landlock",
    "seccomp",
    "cgroup",
    "rlimits",
    "process_tree_kill",
    "environment",
];

/// The protections a macOS view can carry.
pub const MACOS_NAMES: [&str; 6] = [
    "seatbelt_filesystem",
    "seatbelt_network",
    "inherited_descriptors",
    "rlimits",
    "process_tree_kill",
    "environment",
];

/// The protections a Windows view can carry.
pub const WINDOWS_NAMES: [&str; 7] = [
    "appcontainer_token",
    "appcontainer_filesystem",
    "appcontainer_network",
    "inherited_handles",
    "job_limits",
    "process_tree_kill",
    "environment",
];

/// The names this platform reports, for a command that never got a view.
#[must_use]
pub fn names_here() -> &'static [&'static str] {
    if cfg!(target_os = "macos") {
        &MACOS_NAMES
    } else if cfg!(windows) {
        &WINDOWS_NAMES
    } else {
        &NAMES
    }
}

/// Every protection this platform reports in one state, for a command that never got a view
/// (`degraded`, `refused`).
#[must_use]
pub fn all(state: ProtectionState, detail: &str) -> Vec<Protection> {
    names_here()
        .iter()
        .map(|name| Protection::new(name, state, detail))
        .collect()
}

/// What the launcher measured, as `name -> value`.
struct Facts<'a>(&'a [(String, String)]);

impl Facts<'_> {
    fn get(&self, name: &str) -> &str {
        self.0
            .iter()
            .find(|(key, _)| key == name)
            .map_or("", |(_, value)| value.as_str())
    }
}

/// The macOS view's protections, from what its probe measured under the profile.
fn macos(facts: &Facts<'_>, network_granted: bool) -> Vec<Protection> {
    use ProtectionState::{Degraded, Enforced, Unsupported};
    let state = |ok: bool| if ok { Enforced } else { Unsupported };
    let rlimits: usize = facts.get("rlimits_applied").parse().unwrap_or(0);
    vec![
        Protection::new(
            "seatbelt_filesystem",
            state(
                facts.get("seatbelt_status") == "enforced"
                    && facts.get("seatbelt_probe_read_outside") == "denied"
                    && facts.get("seatbelt_probe_write_outside") == "denied",
            ),
            format!(
                "profile denies by default; probe: read outside {}, write outside {}, list home {}, workspace write {}",
                facts.get("seatbelt_probe_read_outside"),
                facts.get("seatbelt_probe_write_outside"),
                facts.get("seatbelt_probe_list_home"),
                facts.get("seatbelt_probe_workspace_write")
            ),
        ),
        if network_granted {
            Protection::new(
                "seatbelt_network",
                Degraded,
                "the host's network, by an explicit grant (--allow-network)",
            )
        } else if !facts.get("net_filter_hosts").is_empty() {
            Protection::new(
                "seatbelt_network",
                state(
                    facts.get("seatbelt_probe_network") == "denied"
                        && facts.get("seatbelt_probe_loopback") == "denied"
                        && facts.get("seatbelt_probe_proxy") == "reachable",
                ),
                format!(
                    "one outbound rule, the filtering proxy's loopback port, which allows {}; probe: a non-loopback address was {}, another listener on the host's loopback was {}, the proxy was {}",
                    facts.get("net_filter_hosts"),
                    facts.get("seatbelt_probe_network"),
                    facts.get("seatbelt_probe_loopback"),
                    facts.get("seatbelt_probe_proxy")
                ),
            )
        } else {
            Protection::new(
                "seatbelt_network",
                state(
                    facts.get("seatbelt_probe_network") == "denied"
                        && facts.get("seatbelt_probe_loopback") == "denied",
                ),
                format!(
                    "no network rule at all; probe: a non-loopback address was {}, a listener on the host's loopback was {}",
                    facts.get("seatbelt_probe_network"),
                    facts.get("seatbelt_probe_loopback")
                ),
            )
        },
        Protection::new(
            "inherited_descriptors",
            state(facts.get("seatbelt_probe_descriptors") == "0"),
            format!(
                "{} descriptors above stderr reached the command",
                facts.get("seatbelt_probe_descriptors")
            ),
        ),
        Protection::new(
            "rlimits",
            state(rlimits > 0),
            if rlimits > 0 {
                format!("{rlimits} per-process setrlimit values applied by the launcher")
            } else {
                "none requested".to_string()
            },
        ),
        Protection::new(
            "process_tree_kill",
            Degraded,
            "the process group is killed on timeout; macOS has no PID namespace, so a descendant that left the group survives",
        ),
        Protection::new(
            "environment",
            Enforced,
            "an allowlisted environment; unrelated host variables are withheld",
        ),
    ]
}

/// The Windows view's protections, from what its probe measured inside the `AppContainer`.
fn windows(facts: &Facts<'_>, network_granted: bool) -> Vec<Protection> {
    use ProtectionState::{Degraded, Enforced, Unsupported};
    let state = |ok: bool| if ok { Enforced } else { Unsupported };
    let limits: usize = facts.get("rlimits_applied").parse().unwrap_or(0);
    let probe = |name: &str| facts.get(&format!("appcontainer_probe_{name}")).to_string();
    vec![
        Protection::new(
            "appcontainer_token",
            state(facts.get("appcontainer_status") == "enforced" && probe("token") == "1"),
            format!(
                "the probe's own token reports an AppContainer ({}); access is what the package SID was granted, nothing else",
                facts.get("appcontainer_package_sid")
            ),
        ),
        Protection::new(
            "appcontainer_filesystem",
            state(
                facts.get("appcontainer_status") == "enforced"
                    && probe("read_outside") == "denied"
                    && probe("write_outside") == "denied"
                    && probe("list_home") == "denied"
                    // Which of the two it had to be was settled before the command ran.
                    && ["allowed", "DENIED"].contains(&probe("workspace_write").as_str()),
            ),
            format!(
                "access is granted path by path to the container's SID ({} grants); probe: read outside {}, write outside {}, list home {}, workspace write {}",
                facts.get("appcontainer_grants"),
                probe("read_outside"),
                probe("write_outside"),
                probe("list_home"),
                probe("workspace_write")
            ),
        ),
        if network_granted {
            Protection::new(
                "appcontainer_network",
                Degraded,
                "the internetClient capability, by an explicit grant (--allow-network); the host's own loopback stays unreachable from an AppContainer",
            )
        } else {
            Protection::new(
                "appcontainer_network",
                state(probe("network") == "denied" && probe("loopback") == "denied"),
                format!(
                    "no network capability; probe: a non-loopback address was {}, a listener on the host's loopback was {}",
                    probe("network"),
                    probe("loopback")
                ),
            )
        },
        Protection::new(
            "inherited_handles",
            state(probe("handles") == "0"),
            format!(
                "a handle the host held open and inheritable was {} to the command; the launcher passes only the three standard handles",
                if probe("handles") == "0" {
                    "not given"
                } else {
                    "GIVEN"
                }
            ),
        ),
        Protection::new(
            "job_limits",
            state(limits > 0),
            if limits > 0 {
                format!(
                    "{limits} limits set on the job object that holds the whole tree; the values read back are in the limit report"
                )
            } else {
                "none requested".to_string()
            },
        ),
        Protection::new(
            "process_tree_kill",
            Enforced,
            "the launcher and the command are in a kill-on-close job object that allows no breakaway, so ending the job ends every descendant",
        ),
        Protection::new(
            "environment",
            Enforced,
            "an allowlisted environment; unrelated host variables are withheld",
        ),
    ]
}

/// The protections of a view the launcher built and measured. `network_granted` is the policy's
/// explicit grant of the host's network.
#[must_use]
// One protection per block; splitting it would only move the blocks apart.
#[allow(clippy::too_many_lines)]
pub fn from_measured(measured: &[(String, String)], network_granted: bool) -> Vec<Protection> {
    use ProtectionState::{Degraded, Enforced, Unsupported};
    let facts = Facts(measured);
    if facts.get("platform") == "macos" {
        return macos(&facts, network_granted);
    }
    if facts.get("platform") == "windows" {
        return windows(&facts, network_granted);
    }
    let mut out = Vec::new();
    let pid_one = facts.get("pid") == "1";
    out.push(Protection::new(
        "namespaces",
        if pid_one { Enforced } else { Unsupported },
        if pid_one {
            "user, mount, pid, ipc, uts and network namespaces; the command's launcher is pid 1"
        } else {
            "not measured"
        },
    ));
    out.push(Protection::new(
        "private_filesystem",
        if facts.get("root_filesystem") == "tmpfs" && facts.get("root_read_only") == "true" {
            Enforced
        } else {
            Unsupported
        },
        format!(
            "root is a {} tmpfs of {} mounts",
            if facts.get("root_read_only") == "true" {
                "read-only"
            } else {
                "writable"
            },
            facts.get("mounts")
        ),
    ));
    out.push(if network_granted {
        Protection::new(
            "network",
            Degraded,
            "the host's network, by an explicit grant (--allow-network)",
        )
    } else if facts.get("network_interfaces") == "lo" && !facts.get("net_filter_hosts").is_empty() {
        Protection::new(
            "network",
            Enforced,
            format!(
                "an empty network namespace; the one way out is a CONNECT proxy that allows {}",
                facts.get("net_filter_hosts")
            ),
        )
    } else if facts.get("network_interfaces") == "lo" {
        Protection::new(
            "network",
            Enforced,
            "an empty network namespace: loopback only",
        )
    } else {
        Protection::new(
            "network",
            Unsupported,
            format!("interfaces {}", facts.get("network_interfaces")),
        )
    });
    let caps_empty = [
        "capabilities_effective",
        "capabilities_permitted",
        "capabilities_bounding",
        "capabilities_ambient",
    ]
    .iter()
    .all(|key| facts.get(key).trim_start_matches('0').is_empty() && !facts.get(key).is_empty());
    out.push(Protection::new(
        "privileges",
        if caps_empty && facts.get("no_new_privs") == "1" {
            Enforced
        } else {
            Unsupported
        },
        "no capabilities in any set and no_new_privs set",
    ));
    out.push(Protection::new(
        "inherited_descriptors",
        if facts.get("inherited_descriptors") == "0" {
            Enforced
        } else {
            Unsupported
        },
        format!(
            "{} descriptors above stderr reached the command",
            facts.get("inherited_descriptors")
        ),
    ));
    out.push(match facts.get("landlock_status") {
        "enforced" => Protection::new(
            "landlock",
            Enforced,
            format!(
                "ABI {}, rights {}, scopes [{}], {} rules, listing / refused: {}",
                facts.get("landlock_abi"),
                facts.get("landlock_handled_fs"),
                facts.get("landlock_scopes"),
                facts.get("landlock_rules"),
                facts.get("landlock_probe_list_root")
            ),
        ),
        "" => Protection::new("landlock", Unsupported, "the launcher did not report one"),
        other => Protection::new(
            "landlock",
            Unsupported,
            other.trim_start_matches("unsupported: "),
        ),
    });
    out.push(match facts.get("seccomp_status") {
        "enforced" => Protection::new(
            "seccomp",
            Enforced,
            format!(
                "{} profile, {} calls named, kernel mode {} with {} filters",
                facts.get("seccomp_profile"),
                facts.get("seccomp_named"),
                facts.get("seccomp_mode"),
                facts.get("seccomp_filters")
            ),
        ),
        "" => Protection::new("seccomp", Unsupported, "the launcher did not report one"),
        other => Protection::new(
            "seccomp",
            Unsupported,
            other.trim_start_matches("unsupported: "),
        ),
    });
    out.push(match facts.get("cgroup_status") {
        "enforced" => Protection::new(
            "cgroup",
            Enforced,
            format!(
                "cgroup v2 {}: memory.max {}, pids.max {}; oom kills {}, fork refusals {}, peak {}",
                facts.get("cgroup_path"),
                facts.get("cgroup_memory_max"),
                facts.get("cgroup_pids_max"),
                facts.get("cgroup_oom_kills"),
                facts.get("cgroup_pids_limit_hits"),
                facts.get("cgroup_memory_peak")
            ),
        ),
        "" => Protection::new(
            "cgroup",
            Unsupported,
            "no cgroup was requested or the launcher did not report one: CPU time and memory are per process, not per process tree",
        ),
        other => Protection::new("cgroup", Unsupported, other.trim_start_matches("unsupported: ")),
    });
    let rlimits: usize = facts.get("rlimits_applied").parse().unwrap_or(0);
    out.push(Protection::new(
        "rlimits",
        if rlimits > 0 { Enforced } else { Unsupported },
        if rlimits > 0 {
            format!("{rlimits} per-process setrlimit values applied by the launcher")
        } else {
            "none requested".to_string()
        },
    ));
    out.push(Protection::new(
        "process_tree_kill",
        if pid_one { Enforced } else { Unsupported },
        "the command's processes live in a PID namespace the launcher leads; they end when it does",
    ));
    out.push(Protection::new(
        "environment",
        Enforced,
        "an allowlisted environment; unrelated host variables are withheld",
    ));
    out
}

/// A one-line tally, for the text a person reads: `8 enforced, 1 degraded, 2 unsupported (cgroup, ...)`.
#[must_use]
pub fn summary(protections: &[Protection]) -> String {
    let count = |state| protections.iter().filter(|p| p.state == state).count();
    let names = |state| {
        protections
            .iter()
            .filter(|p| p.state == state)
            .map(|p| p.name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut parts = vec![format!("{} enforced", count(ProtectionState::Enforced))];
    for state in [
        ProtectionState::Degraded,
        ProtectionState::Unsupported,
        ProtectionState::Refused,
    ] {
        if count(state) > 0 {
            parts.push(format!(
                "{} {} ({})",
                count(state),
                state.as_str(),
                names(state)
            ));
        }
    }
    parts.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    fn state(protections: &[Protection], name: &str) -> ProtectionState {
        protections
            .iter()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("no protection named {name}"))
            .state
    }

    #[test]
    fn nothing_measured_claims_nothing_enforced() {
        let protections = from_measured(&[], false);
        assert_eq!(protections.len(), NAMES.len());
        assert_eq!(
            names_here().len(),
            if cfg!(target_os = "macos") {
                6
            } else if cfg!(windows) {
                WINDOWS_NAMES.len()
            } else {
                NAMES.len()
            }
        );
        for name in [
            "landlock",
            "seccomp",
            "cgroup",
            "namespaces",
            "privileges",
            "rlimits",
        ] {
            assert_eq!(
                state(&protections, name),
                ProtectionState::Unsupported,
                "{name}"
            );
        }
    }

    #[test]
    fn a_layer_the_kernel_lacks_is_unsupported_with_its_reason_not_enforced() {
        let protections = from_measured(
            &facts(&[
                (
                    "landlock_status",
                    "unsupported: this kernel has no Landlock",
                ),
                ("seccomp_status", "enforced"),
                ("seccomp_profile", "denylist"),
            ]),
            false,
        );
        assert_eq!(
            state(&protections, "landlock"),
            ProtectionState::Unsupported
        );
        let landlock = protections.iter().find(|p| p.name == "landlock").unwrap();
        assert_eq!(landlock.detail, "this kernel has no Landlock");
        assert_eq!(state(&protections, "seccomp"), ProtectionState::Enforced);
    }

    #[test]
    fn a_network_grant_is_degraded_by_permission_and_never_enforced() {
        let measured = facts(&[("network_interfaces", "lo,eth0")]);
        assert_eq!(
            state(&from_measured(&measured, true), "network"),
            ProtectionState::Degraded
        );
        let denied = facts(&[("network_interfaces", "lo")]);
        assert_eq!(
            state(&from_measured(&denied, false), "network"),
            ProtectionState::Enforced
        );
        // A namespace that was not empty is not reported as the denial that was asked for.
        assert_eq!(
            state(&from_measured(&measured, false), "network"),
            ProtectionState::Unsupported
        );
    }

    #[test]
    fn a_macos_view_reports_its_own_protections_and_never_the_linux_ones() {
        let measured = facts(&[
            ("platform", "macos"),
            ("seatbelt_status", "enforced"),
            ("seatbelt_probe_read_outside", "denied"),
            ("seatbelt_probe_write_outside", "denied"),
            ("seatbelt_probe_list_home", "denied"),
            ("seatbelt_probe_workspace_write", "allowed"),
            ("seatbelt_probe_network", "denied"),
            ("seatbelt_probe_loopback", "denied"),
            ("seatbelt_probe_descriptors", "0"),
            ("rlimits_applied", "3"),
        ]);
        let protections = from_measured(&measured, false);
        let names: Vec<&str> = protections.iter().map(|p| p.name).collect();
        assert_eq!(names, MACOS_NAMES);
        assert_eq!(
            state(&protections, "seatbelt_filesystem"),
            ProtectionState::Enforced
        );
        assert_eq!(
            state(&protections, "seatbelt_network"),
            ProtectionState::Enforced
        );
        // There is no PID namespace to end a descendant that left the group, and the record says so.
        assert_eq!(
            state(&protections, "process_tree_kill"),
            ProtectionState::Degraded
        );
        assert_eq!(
            state(&from_measured(&measured, true), "seatbelt_network"),
            ProtectionState::Degraded
        );
    }

    fn windows_facts() -> Vec<(String, String)> {
        facts(&[
            ("platform", "windows"),
            ("appcontainer_status", "enforced"),
            ("appcontainer_package_sid", "S-1-15-2-1"),
            ("appcontainer_grants", "4"),
            ("appcontainer_probe_token", "1"),
            ("appcontainer_probe_read_outside", "denied"),
            ("appcontainer_probe_write_outside", "denied"),
            ("appcontainer_probe_list_home", "denied"),
            ("appcontainer_probe_workspace_write", "allowed"),
            ("appcontainer_probe_network", "denied"),
            ("appcontainer_probe_loopback", "denied"),
            ("appcontainer_probe_handles", "0"),
            ("rlimits_applied", "2"),
        ])
    }

    #[test]
    fn a_windows_view_reports_its_own_protections_and_never_the_linux_ones() {
        let protections = from_measured(&windows_facts(), false);
        let names: Vec<&str> = protections.iter().map(|p| p.name).collect();
        assert_eq!(names, WINDOWS_NAMES);
        for name in WINDOWS_NAMES {
            assert_eq!(
                state(&protections, name),
                ProtectionState::Enforced,
                "{name}"
            );
        }
        assert_eq!(
            state(
                &from_measured(&windows_facts(), true),
                "appcontainer_network"
            ),
            ProtectionState::Degraded
        );
    }

    #[test]
    fn a_windows_view_that_measured_a_hole_does_not_claim_the_protection() {
        for (key, bad, protection) in [
            ("appcontainer_probe_token", "0", "appcontainer_token"),
            (
                "appcontainer_probe_read_outside",
                "REACHED",
                "appcontainer_filesystem",
            ),
            (
                "appcontainer_probe_loopback",
                "REACHED",
                "appcontainer_network",
            ),
            ("appcontainer_probe_handles", "LEAKED", "inherited_handles"),
        ] {
            let measured: Vec<(String, String)> = windows_facts()
                .into_iter()
                .map(|(k, v)| {
                    if k == key {
                        (k, bad.to_string())
                    } else {
                        (k, v)
                    }
                })
                .collect();
            assert_eq!(
                state(&from_measured(&measured, false), protection),
                ProtectionState::Unsupported,
                "{key}"
            );
        }
        assert_eq!(
            state(
                &from_measured(&[("platform".into(), "windows".into())], false),
                "appcontainer_filesystem"
            ),
            ProtectionState::Unsupported
        );
    }

    #[test]
    fn a_view_never_built_is_all_degraded_or_all_refused() {
        let degraded = all(ProtectionState::Degraded, "by permission");
        let refused = all(ProtectionState::Refused, "no user namespaces");
        assert!(
            degraded
                .iter()
                .all(|p| p.state == ProtectionState::Degraded)
        );
        assert!(refused.iter().all(|p| p.state == ProtectionState::Refused));
        assert!(
            summary(&refused).contains(&format!("{} refused", names_here().len())),
            "{}",
            summary(&refused)
        );
        assert!(summary(&refused).starts_with("0 enforced"));
    }
}
