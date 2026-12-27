//! The execution trust boundary, as the agent states and records it.
//!
//! `aporia_sandbox` knows how to build a restricted view for one command. This module is the
//! agent's side of that: what a *session* asks for, what each kind of command gets, and how the
//! choice is written down so that a resumed investigation and a report read the same thing the
//! original run was started with.
//!
//! The model has no say in any of it. A session is started with an [`IsolationConfig`]; its mode
//! (refuse or, by a person's explicit choice, degrade), its network grant and its extra read-only
//! exposures are fixed at that moment, recorded in `session.started`, and applied by the host to
//! every program the agent starts. What the model controls is the argv of an approved program, and
//! nothing about where it runs.
//!
//! Three kinds of command, three least-privilege views:
//!
//! | command | writable | read-only | network |
//! |---|---|---|---|
//! | a project program (`run_command`) | the workspace | system, toolchain, session exposures | the session's grant |
//! | the instrument (`instrument_run`, `prove_model`) | the workspace | system, the `aporia` binary | never |
//! | `git` on the source (`source_git`) | nothing | system, the source project | never |

use crate::json;
use aporia_sandbox::exposure::{system_directories, toolchain};
use aporia_sandbox::{
    DEFAULT_TMP_BYTES, IsolationMode, IsolationPolicy, NetworkAccess, NetworkFilter,
    SeccompProfile, check_exposure,
};
use aporia_store::Json;
use std::path::{Path, PathBuf};

/// What a session asked for. Fixed when it starts; a resume reads it back from the record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsolationConfig {
    /// Refuse to run when the view cannot be enforced, or (only if a person said so) run degraded.
    pub mode: IsolationMode,
    /// Whether project programs may use the host's network. Denied unless granted here.
    pub network: NetworkAccess,
    /// `--ask-network`: the host's network is granted to a plan's programs only if the plan asks for it
    /// and the person approves it with the rest of the scope. The ceiling; it never grants by itself,
    /// and it is exclusive with a blanket `network: Allowed`.
    pub ask_network: bool,
    /// `--allow-host`: project programs may reach these hosts and no others, through the sandbox's
    /// filtering proxy (Linux only; elsewhere the program is refused, not run with more). Exclusive
    /// with `network: Allowed` and with `ask_network`: a narrow grant and a blanket one in one session
    /// would leave it unclear which a command had.
    pub network_hosts: Option<NetworkFilter>,
    /// Directories beyond the toolchain that project programs may read: a dependency cache.
    pub expose_read_only: Vec<PathBuf>,
    /// Refuse to run a program unless this kernel applied both the Landlock ruleset and the seccomp
    /// filter (`--require-hardening`). Off by default: a layer the kernel lacks is reported as
    /// `unsupported` on every command instead.
    pub require_hardening: bool,
    /// The system-call filter programs run under: the denylist, or (`--seccomp-profile allowlist`)
    /// the default-deny list of calls ordinary builds were measured to use.
    pub seccomp: SeccompProfile,
    /// Whether programs get what is installed for the project (`dependencies`). False in a record written
    /// before the host looked for it, and with `--no-dependencies`.
    pub project_dependencies: bool,
    pub comparison: Comparison,
}

/// Whether a command that runs after a change is also run on the original files, to say what differs
/// (`before`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Comparison {
    #[default]
    WithOriginal,
    /// `--no-comparison`.
    Off,
}

impl Default for IsolationConfig {
    fn default() -> Self {
        Self {
            mode: IsolationMode::Enforce,
            network: NetworkAccess::Denied,
            ask_network: false,
            network_hosts: None,
            expose_read_only: Vec::new(),
            require_hardening: false,
            seccomp: SeccompProfile::Denylist,
            project_dependencies: false,
            comparison: Comparison::WithOriginal,
        }
    }
}

impl IsolationConfig {
    /// The explicit choice to run programs without a view when one cannot be built, which is what
    /// `--allow-degraded-sandbox` records. Harnesses that exercise the engine's loop rather than
    /// the sandbox use it so that their commands run wherever the tests do; every result they get
    /// says `degraded`.
    #[must_use]
    pub fn degraded() -> Self {
        Self {
            mode: IsolationMode::AllowDegraded,
            ..Self::default()
        }
    }

    /// The record's form. Written once, in `session.started`.
    #[must_use]
    pub fn to_json(&self) -> Json {
        let mut fields = vec![
            ("mode", Json::text(self.mode.as_str())),
            ("network", Json::text(self.network.as_str())),
            (
                "expose_read_only",
                Json::Arr(
                    self.expose_read_only
                        .iter()
                        .map(|path| Json::text(path.to_string_lossy().to_string()))
                        .collect(),
                ),
            ),
            ("require_hardening", Json::Bool(self.require_hardening)),
            ("seccomp_profile", Json::text(self.seccomp.as_str())),
        ];
        if self.project_dependencies {
            fields.push(("project_dependencies", Json::Bool(true)));
        }
        if self.comparison == Comparison::Off {
            fields.push(("compare_with_original", Json::Bool(false)));
        }
        // Written only when set, so a session that does not ask for the network records exactly the
        // bytes it did before the flag existed.
        if self.ask_network {
            fields.push(("ask_network", Json::Bool(true)));
        }
        if let Some(filter) = &self.network_hosts {
            fields.push((
                "network_hosts",
                Json::Arr(filter.describe().iter().map(Json::text).collect()),
            ));
            if filter.allow_private_addresses {
                fields.push(("network_private_addresses", Json::Bool(true)));
            }
        }
        Json::object(fields)
    }

    /// Read the form back. A record that has none was written before isolation existed; it resumes
    /// under the default, which refuses to run without isolation, rather than inheriting a
    /// permission nobody gave.
    pub fn from_json(value: Option<&Json>) -> Result<Self, String> {
        let Some(value) = value else {
            return Ok(Self::default());
        };
        let fields = json::fields(value)
            .ok_or_else(|| "the isolation record is not an object".to_string())?;
        json::only(
            fields,
            &[
                "mode",
                "network",
                "expose_read_only",
                "require_hardening",
                "seccomp_profile",
                "ask_network",
                "network_hosts",
                "network_private_addresses",
                "project_dependencies",
                "compare_with_original",
            ],
        )?;
        let mode = match json::string(fields, "mode")? {
            "enforce" => IsolationMode::Enforce,
            "allow_degraded" => IsolationMode::AllowDegraded,
            other => return Err(format!("unknown isolation mode `{other}`")),
        };
        let network = match json::string(fields, "network")? {
            "denied" => NetworkAccess::Denied,
            "allowed" => NetworkAccess::Allowed,
            other => return Err(format!("unknown network setting `{other}`")),
        };
        let expose_read_only = json::string_array(fields, "expose_read_only")?
            .into_iter()
            .map(PathBuf::from)
            .collect();
        // Absent in a record written before the flag existed, which did not require it.
        let require_hardening = match json::field(fields, "require_hardening") {
            None => false,
            Some(value) => value
                .as_bool()
                .ok_or_else(|| "`require_hardening` is not true or false".to_string())?,
        };
        let seccomp = match json::optional_string(fields, "seccomp_profile")? {
            None => SeccompProfile::Denylist,
            Some(name) => SeccompProfile::parse(name)?,
        };
        let ask_network = match json::field(fields, "ask_network") {
            None => false,
            Some(value) => value
                .as_bool()
                .ok_or_else(|| "`ask_network` is not true or false".to_string())?,
        };
        if ask_network && network == NetworkAccess::Allowed {
            return Err(
                "`ask_network` and a blanket network grant are exclusive; the record contradicts itself"
                    .to_string(),
            );
        }
        let network_hosts = if json::field(fields, "network_hosts").is_some() {
            let mut filter = NetworkFilter::parse(json::string_array(fields, "network_hosts")?)
                .map_err(|reason| format!("`network_hosts`: {reason}"))?;
            match json::field(fields, "network_private_addresses") {
                None => {}
                Some(value) if value.as_bool() == Some(true) => {
                    filter = filter.with_private_addresses();
                }
                Some(_) => {
                    return Err("`network_private_addresses` must be true when present".to_string());
                }
            }
            Some(filter)
        } else {
            None
        };
        if network_hosts.is_some() && (ask_network || network == NetworkAccess::Allowed) {
            return Err(
                "`network_hosts` and a blanket or asked network grant are exclusive; the record contradicts itself"
                    .to_string(),
            );
        }
        Ok(Self {
            mode,
            network,
            ask_network,
            network_hosts,
            expose_read_only,
            require_hardening,
            seccomp,
            project_dependencies: json::field(fields, "project_dependencies")
                .and_then(Json::as_bool)
                .unwrap_or(false),
            comparison: match json::field(fields, "compare_with_original").and_then(Json::as_bool) {
                Some(false) => Comparison::Off,
                _ => Comparison::WithOriginal,
            },
        })
    }

    /// A line for a person: what the session was started with, in the words of the flags.
    #[must_use]
    pub fn describe(&self) -> String {
        let mut text = match self.mode {
            IsolationMode::Enforce => "isolation required".to_string(),
            IsolationMode::AllowDegraded => {
                "isolation DEGRADED BY PERMISSION (a program runs unisolated if the view cannot be built)"
                    .to_string()
            }
        };
        text.push_str(match (self.network, self.ask_network) {
            (NetworkAccess::Allowed, _) => "; network ALLOWED for project programs",
            (NetworkAccess::Denied, true) => "; network only if the approved plan asks for it",
            (NetworkAccess::Denied, false) if self.network_hosts.is_some() => "",
            (NetworkAccess::Denied, false) => "; network denied",
        });
        if let Some(filter) = &self.network_hosts {
            text.push_str("; network only to ");
            text.push_str(&filter.describe().join(", "));
            if filter.allow_private_addresses {
                text.push_str(" (private addresses allowed)");
            }
        }
        if self.require_hardening {
            text.push_str("; Landlock and seccomp required");
        }
        if self.seccomp == SeccompProfile::Allowlist {
            text.push_str("; strict system-call allowlist");
        }
        if !self.expose_read_only.is_empty() {
            text.push_str("; read-only exposures: ");
            text.push_str(
                &self
                    .expose_read_only
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        text
    }
}

impl IsolationConfig {
    /// Whether a command of `role` may use the host's network, given the scope a person approved.
    ///
    /// The instrument never does. A blanket grant (`--allow-network`) gives it to project programs
    /// as it always did. `--ask-network` gives it only while the approved scope says so: no approved
    /// scope, or one that does not ask, is no network, and so is a scope that asks inside a session
    /// that was not started with the flag (the ceiling is checked again here, so a record that
    /// contradicts its own configuration cannot grant what the command line did not).
    #[must_use]
    pub fn network_for(&self, role: Role, scope: Option<&crate::scope::Scope>) -> NetworkAccess {
        if role != Role::Project {
            return NetworkAccess::Denied;
        }
        if self.network == NetworkAccess::Allowed {
            return NetworkAccess::Allowed;
        }
        if self.ask_network && scope.is_some_and(|scope| scope.allow_network) {
            NetworkAccess::Allowed
        } else {
            NetworkAccess::Denied
        }
    }
}

impl IsolationConfig {
    /// The hosts a command of `role` may reach through the filtering proxy, if it is to be filtered:
    /// the session's own `--allow-host` list, or the hosts the approved plan asked for inside a
    /// session started with `--ask-network`. Never the instrument or `git`.
    #[must_use]
    pub fn network_filter_for(
        &self,
        role: Role,
        scope: Option<&crate::scope::Scope>,
    ) -> Option<NetworkFilter> {
        if role != Role::Project {
            return None;
        }
        if let Some(filter) = &self.network_hosts {
            return Some(filter.clone());
        }
        if self.ask_network && self.network == NetworkAccess::Denied {
            return scope.and_then(|scope| scope.host_filter().ok().flatten());
        }
        None
    }
}

/// Which kind of command a view is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// A program the plan approved, working on the project in the workspace.
    Project,
    /// The `aporia` binary running the instrument on a model in the workspace.
    Instrument,
    /// `git` reading the original project's history.
    SourceRead,
}

/// The session's configuration and where its record lives, enough to build a view per command.
#[derive(Clone, Debug)]
pub struct IsolationSettings {
    pub config: IsolationConfig,
    record_root: PathBuf,
    dependencies: crate::dependencies::Dependencies,
}

impl IsolationSettings {
    #[must_use]
    pub fn new(config: IsolationConfig, record_root: &Path) -> Self {
        Self {
            config,
            record_root: record_root.to_path_buf(),
            dependencies: crate::dependencies::Dependencies::default(),
        }
    }

    /// Let project programs read what is installed for the project.
    #[must_use]
    pub fn with_dependencies(mut self, found: &crate::dependencies::Dependencies) -> Self {
        self.dependencies = found.clone();
        self
    }

    /// The view for one command, from the machine as it is now.
    pub fn policy(
        &self,
        role: Role,
        workspace: &Path,
        source: &Path,
        instrument: &Path,
        approved: Option<&crate::scope::Scope>,
    ) -> Result<IsolationPolicy, String> {
        let record = self
            .record_root
            .canonicalize()
            .map_err(|error| format!("the record directory is not usable: {error}"))?;
        // Outside every exposure: the record's own directory holds the journal and the workspace
        // copy, and only the workspace below it is shown.
        let scratch = record.join("scratch");
        std::fs::create_dir_all(&scratch)
            .map_err(|error| format!("cannot create {}: {error}", scratch.display()))?;
        let home_directory = std::env::var_os("HOME").map(PathBuf::from);
        let home = home_directory.as_deref();
        let mut policy = IsolationPolicy::new(scratch)
            .with_mode(self.config.mode)
            .with_network(NetworkAccess::Denied);
        if self.config.require_hardening {
            policy = policy.require_hardening();
        }
        policy = policy.with_seccomp(self.config.seccomp);
        policy.tmp_bytes = DEFAULT_TMP_BYTES;
        for directory in system_directories() {
            policy = policy.expose_read_only(&directory);
        }
        match role {
            Role::Project => {
                let private_home = record.join("home");
                std::fs::create_dir_all(&private_home).map_err(|error| {
                    format!("cannot create {}: {error}", private_home.display())
                })?;
                policy = policy
                    .expose_read_write(workspace)
                    .with_home(&private_home)
                    .with_network(self.config.network_for(role, approved));
                if let Some(filter) = self.config.network_filter_for(role, approved) {
                    // The host's own proxy is read when the command starts, not stored: a session
                    // resumed on another network uses that network's.
                    policy = policy.with_network_filter(filter.with_upstream_from_env()?);
                }
                let path = std::env::var("PATH").unwrap_or_default();
                let found = toolchain(
                    &path,
                    home,
                    std::env::var_os("CARGO_HOME").map(PathBuf::from).as_deref(),
                    std::env::var_os("RUSTUP_HOME")
                        .map(PathBuf::from)
                        .as_deref(),
                );
                for exposed in found.read_only {
                    policy = policy.expose_read_only(&exposed);
                }
                for (name, value) in found.env {
                    policy = policy.with_env(&name, &value);
                }
                self.dependencies.furnish(&private_home).map_err(|error| {
                    format!("cannot prepare {}: {error}", private_home.display())
                })?;
                for exposed in self.dependencies.read_only() {
                    policy = policy.expose_read_only(&exposed);
                }
                for exposed in &self.config.expose_read_only {
                    check_exposure(exposed, home)?;
                    policy = policy.expose_read_only(exposed);
                }
            }
            Role::Instrument => {
                let private_home = record.join("home");
                std::fs::create_dir_all(&private_home).map_err(|error| {
                    format!("cannot create {}: {error}", private_home.display())
                })?;
                policy = policy
                    .expose_read_write(workspace)
                    .with_home(&private_home)
                    .expose_read_only(instrument);
            }
            Role::SourceRead => {
                let source = source
                    .canonicalize()
                    .map_err(|error| format!("the source is not usable: {error}"))?;
                policy = policy.expose_read_only(&source);
            }
        }
        Ok(policy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approved(network: bool) -> crate::scope::Scope {
        crate::scope::Scope {
            allow_exec: vec!["node".to_string()],
            allow_write: false,
            allow_network: network,
            network_hosts: Vec::new(),
            max_turns: 4,
            max_tool_calls: 8,
            timeout_ms: 1_000,
        }
    }

    #[test]
    fn the_network_a_command_gets_follows_the_flags_and_the_approved_scope() {
        let denied = IsolationConfig::default();
        let asking = IsolationConfig {
            ask_network: true,
            ..IsolationConfig::default()
        };
        let blanket = IsolationConfig {
            network: NetworkAccess::Allowed,
            ..IsolationConfig::default()
        };
        let (yes, no) = (approved(true), approved(false));
        // Without either flag nothing grants it, whatever a scope says.
        assert_eq!(
            denied.network_for(Role::Project, Some(&yes)),
            NetworkAccess::Denied
        );
        // --ask-network: only an approved scope that asks, never none, never one that does not.
        assert_eq!(
            asking.network_for(Role::Project, Some(&yes)),
            NetworkAccess::Allowed
        );
        assert_eq!(
            asking.network_for(Role::Project, Some(&no)),
            NetworkAccess::Denied
        );
        assert_eq!(
            asking.network_for(Role::Project, None),
            NetworkAccess::Denied
        );
        // --allow-network: every project program, as before.
        assert_eq!(
            blanket.network_for(Role::Project, None),
            NetworkAccess::Allowed
        );
        // The instrument never reaches the network, under any of them.
        for config in [&denied, &asking, &blanket] {
            assert_eq!(
                config.network_for(Role::Instrument, Some(&yes)),
                NetworkAccess::Denied
            );
        }
    }

    #[test]
    fn asking_for_the_network_is_recorded_only_when_set_and_cannot_contradict_a_blanket_grant() {
        // A session that does not ask records the bytes it always did.
        assert!(
            !IsolationConfig::default()
                .to_json()
                .to_compact()
                .contains("ask_network")
        );
        let asking = IsolationConfig {
            ask_network: true,
            ..IsolationConfig::default()
        };
        let restored = IsolationConfig::from_json(Some(&asking.to_json())).expect("parse");
        assert_eq!(restored, asking);
        assert!(asking.describe().contains("only if the approved plan asks"));
        assert!(
            !asking.describe().contains("network denied"),
            "a session that may be granted the network must not also say it is denied"
        );
        let contradiction = Json::parse(
            r#"{"mode":"enforce","network":"allowed","expose_read_only":[],"ask_network":true}"#,
        )
        .expect("json");
        assert!(
            IsolationConfig::from_json(Some(&contradiction))
                .expect_err("contradiction")
                .contains("exclusive")
        );
    }

    #[test]
    fn the_default_refuses_to_run_without_isolation_and_denies_the_network() {
        let config = IsolationConfig::default();
        assert_eq!(config.mode, IsolationMode::Enforce);
        assert_eq!(config.network, NetworkAccess::Denied);
        assert!(config.describe().contains("network denied"));
    }

    #[test]
    fn a_host_filter_is_recorded_only_when_set_and_round_trips() {
        let plain = IsolationConfig::default().to_json().to_compact();
        assert!(!plain.contains("network_hosts"), "{plain}");
        let filter = NetworkFilter::parse(["crates.io", "*.crates.io:443", "example.org:8443"])
            .expect("rules");
        let config = IsolationConfig {
            network_hosts: Some(filter.clone()),
            ..IsolationConfig::default()
        };
        let text = config.to_json().to_compact();
        assert!(
            text.contains(r#""network_hosts":["crates.io","*.crates.io","example.org:8443"]"#),
            "{text}"
        );
        assert!(!text.contains("network_private_addresses"), "{text}");
        assert_eq!(
            IsolationConfig::from_json(Some(&config.to_json())).expect("parse"),
            config
        );
        let private = IsolationConfig {
            network_hosts: Some(filter.with_private_addresses()),
            ..IsolationConfig::default()
        };
        assert!(
            private
                .to_json()
                .to_compact()
                .contains("network_private_addresses")
        );
        assert_eq!(
            IsolationConfig::from_json(Some(&private.to_json())).expect("parse"),
            private
        );
        assert!(
            config.describe().contains("network only to crates.io"),
            "{}",
            config.describe()
        );
        assert!(
            !config.describe().contains("network denied"),
            "{}",
            config.describe()
        );
    }

    #[test]
    fn a_record_that_names_hosts_and_a_blanket_grant_contradicts_itself() {
        for extra in [r#","network":"allowed""#, r#","ask_network":true"#] {
            let mut text = IsolationConfig {
                network_hosts: Some(NetworkFilter::parse(["crates.io"]).expect("rules")),
                ..IsolationConfig::default()
            }
            .to_json()
            .to_compact();
            if extra.contains("network\":\"allowed") {
                text = text.replace(r#""network":"denied""#, r#""network":"allowed""#);
            } else {
                text = text.replace('}', &format!("{extra}}}"));
            }
            let parsed = Json::parse(&text).expect("json");
            let error = IsolationConfig::from_json(Some(&parsed)).expect_err("a contradiction");
            assert!(error.contains("exclusive"), "{error}");
        }
        let bad = Json::parse(r#"{"mode":"enforce","network":"denied","expose_read_only":[],"require_hardening":false,"seccomp_profile":"denylist","network_hosts":["localhost"]}"#).expect("json");
        assert!(
            IsolationConfig::from_json(Some(&bad))
                .expect_err("a bad rule")
                .contains("network_hosts")
        );
    }

    #[test]
    fn a_config_round_trips_through_the_record() {
        let config = IsolationConfig {
            mode: IsolationMode::AllowDegraded,
            network: NetworkAccess::Allowed,
            ask_network: false,
            network_hosts: None,
            expose_read_only: vec![PathBuf::from("/opt/cache")],
            require_hardening: true,
            seccomp: SeccompProfile::Allowlist,
            project_dependencies: true,
            comparison: Comparison::Off,
        };
        let restored = IsolationConfig::from_json(Some(&config.to_json())).expect("parse");
        assert_eq!(restored, config);
        assert!(config.describe().contains("DEGRADED"));
        assert!(config.describe().contains("ALLOWED"));
        assert!(config.describe().contains("Landlock and seccomp required"));
        assert!(config.describe().contains("strict system-call allowlist"));
    }

    #[test]
    fn a_record_from_before_the_flag_resumes_without_requiring_hardening() {
        let old = Json::parse(r#"{"mode":"enforce","network":"denied","expose_read_only":[]}"#)
            .expect("json");
        let config = IsolationConfig::from_json(Some(&old)).expect("parse");
        assert!(!config.require_hardening);
    }

    #[test]
    fn a_record_without_the_field_resumes_under_the_strict_default() {
        assert_eq!(
            IsolationConfig::from_json(None).expect("default"),
            IsolationConfig::default()
        );
    }

    #[test]
    fn an_unknown_mode_is_a_refusal_not_a_guess() {
        let value =
            Json::parse(r#"{"mode":"permissive","network":"denied","expose_read_only":[]}"#)
                .expect("json");
        assert!(IsolationConfig::from_json(Some(&value)).is_err());
    }
}
