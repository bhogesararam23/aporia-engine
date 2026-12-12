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
//! | the instrument (`instrument_run`) | the workspace | system, the `aporia` binary | never |
//! | `git` on the source (`source_git`) | nothing | system, the source project | never |

use crate::json;
use aporia_sandbox::exposure::{system_directories, toolchain};
use aporia_sandbox::{
    DEFAULT_TMP_BYTES, IsolationMode, IsolationPolicy, NetworkAccess, SeccompProfile,
    check_exposure,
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
    /// Directories beyond the toolchain that project programs may read: a dependency cache.
    pub expose_read_only: Vec<PathBuf>,
    /// Refuse to run a program unless this kernel applied both the Landlock ruleset and the seccomp
    /// filter (`--require-hardening`). Off by default: a layer the kernel lacks is reported as
    /// `unsupported` on every command instead.
    pub require_hardening: bool,
    /// The system-call filter programs run under: the denylist, or (`--seccomp-profile allowlist`)
    /// the default-deny list of calls ordinary builds were measured to use.
    pub seccomp: SeccompProfile,
}

impl Default for IsolationConfig {
    fn default() -> Self {
        Self {
            mode: IsolationMode::Enforce,
            network: NetworkAccess::Denied,
            expose_read_only: Vec::new(),
            require_hardening: false,
            seccomp: SeccompProfile::Denylist,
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
        Json::object(vec![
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
        ])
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
        Ok(Self {
            mode,
            network,
            expose_read_only,
            require_hardening,
            seccomp,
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
        text.push_str(match self.network {
            NetworkAccess::Denied => "; network denied",
            NetworkAccess::Allowed => "; network ALLOWED for project programs",
        });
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
}

impl IsolationSettings {
    #[must_use]
    pub fn new(config: IsolationConfig, record_root: &Path) -> Self {
        Self {
            config,
            record_root: record_root.to_path_buf(),
        }
    }

    /// The view for one command, from the machine as it is now.
    pub fn policy(
        &self,
        role: Role,
        workspace: &Path,
        source: &Path,
        instrument: &Path,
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
                    .with_network(self.config.network);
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

    #[test]
    fn the_default_refuses_to_run_without_isolation_and_denies_the_network() {
        let config = IsolationConfig::default();
        assert_eq!(config.mode, IsolationMode::Enforce);
        assert_eq!(config.network, NetworkAccess::Denied);
        assert!(config.describe().contains("network denied"));
    }

    #[test]
    fn a_config_round_trips_through_the_record() {
        let config = IsolationConfig {
            mode: IsolationMode::AllowDegraded,
            network: NetworkAccess::Allowed,
            expose_read_only: vec![PathBuf::from("/opt/cache")],
            require_hardening: true,
            seccomp: SeccompProfile::Allowlist,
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
