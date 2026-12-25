//! Flag parsing shared by `aporia investigate`, `aporia agent` and `aporia agent resume`.
//!
//! The three commands used to carry three copies of the same loop, and the copies had drifted: one
//! range-checked `--max-turns` and the others did not. What a flag means is decided here, once. Each
//! command owns only the flags that are its own (`--approve`, `--allow-write`, `--batch`) and its
//! defaults.

use aporia_agent::ProviderSpec;
use aporia_agent::isolation::{Comparison, IsolationConfig};
use aporia_agent::provider::ModelProvider;
use aporia_sandbox::{IsolationMode, NetworkAccess, NetworkFilter, SeccompProfile, check_exposure};
use std::path::PathBuf;

pub const DEFAULT_WORKDIR: &str = ".aporia/investigations";
/// How long one request to the model may take in total (name lookup, connection, handshake, request
/// and response). `--provider-timeout` changes it; `--timeout` is the investigation's own budget.
pub const DEFAULT_PROVIDER_TIMEOUT_MS: u64 = 120_000;
pub const MAX_PROVIDER_TIMEOUT_MS: u64 = 3_600_000;

/// The provider to use when `--provider` is not given, and the two settings that go with it.
pub const PROVIDER_VARIABLE: &str = "APORIA_PROVIDER";
pub const MODEL_VARIABLE: &str = "APORIA_MODEL";
pub const API_KEY_ENV_VARIABLE: &str = "APORIA_API_KEY_ENV";

/// A walk over the command line: the flag, then (for flags that take one) its value.
#[derive(Debug)]
pub struct Cursor<'a> {
    flags: &'a [String],
    index: usize,
}

impl<'a> Cursor<'a> {
    #[must_use]
    pub fn new(flags: &'a [String]) -> Self {
        Self { flags, index: 0 }
    }

    /// The next word, or `None` at the end.
    pub fn next_word(&mut self) -> Option<&'a str> {
        let word = self.flags.get(self.index)?;
        self.index += 1;
        Some(word.as_str())
    }

    /// The value of `name`, which is the next word.
    ///
    /// # Errors
    /// `name needs a value` when the command line ends.
    pub fn value(&mut self, name: &str) -> Result<String, String> {
        let value = self
            .flags
            .get(self.index)
            .cloned()
            .ok_or_else(|| format!("{name} needs a value"))?;
        self.index += 1;
        Ok(value)
    }

    /// The value of `name` read as a number.
    ///
    /// # Errors
    /// A missing or non-numeric value.
    pub fn number<T: std::str::FromStr>(&mut self, name: &str) -> Result<T, String> {
        self.value(name)?
            .parse()
            .map_err(|_| format!("{name} needs a number"))
    }
}

/// The model-provider flags: `--provider`, `--model`, `--api-key-env`, `--ca-file`,
/// `--provider-timeout`.
#[derive(Debug, Default)]
pub struct ProviderFlags {
    spec: Option<ProviderSpec>,
    model: Option<String>,
    api_key_env: Option<String>,
    ca_file: Option<PathBuf>,
    timeout_ms: Option<u64>,
}

impl ProviderFlags {
    /// Consume `word` if it is one of this group's flags.
    ///
    /// # Errors
    /// A flag of the group with a missing or invalid value.
    pub fn accept(&mut self, word: &str, cursor: &mut Cursor<'_>) -> Result<bool, String> {
        match word {
            "--provider" => self.spec = Some(ProviderSpec::parse(&cursor.value("--provider")?)?),
            "--model" => self.model = Some(cursor.value("--model")?),
            "--api-key-env" => self.api_key_env = Some(cursor.value("--api-key-env")?),
            "--ca-file" => self.ca_file = Some(PathBuf::from(cursor.value("--ca-file")?)),
            "--provider-timeout" => {
                let milliseconds: u64 = cursor.number("--provider-timeout")?;
                if milliseconds == 0 || milliseconds > MAX_PROVIDER_TIMEOUT_MS {
                    return Err(format!(
                        "--provider-timeout must be between 1 and {MAX_PROVIDER_TIMEOUT_MS} milliseconds"
                    ));
                }
                self.timeout_ms = Some(milliseconds);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The cross-flag checks: a provider is required, and the flags must fit it.
    ///
    /// # Errors
    /// One readable sentence.
    pub fn finish(self) -> Result<ProviderChoice, String> {
        self.finish_with(environment)
    }

    /// [`Self::finish`] with the environment to read. A provider named on the command line takes nothing
    /// from it: a key meant for one endpoint must not reach another.
    fn finish_with(
        mut self,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Result<ProviderChoice, String> {
        self.take_environment(variable)?;
        let spec = self.spec.ok_or_else(|| {
            format!(
                "--provider is required (or set {PROVIDER_VARIABLE}): the model server to use, such as http://127.0.0.1:11434/v1. `aporia doctor` finds the ones running here"
            )
        })?;
        spec.check_flags(
            self.model.as_deref(),
            self.api_key_env.as_deref(),
            self.ca_file.as_deref(),
        )?;
        Ok(ProviderChoice {
            spec,
            model: self.model,
            api_key_env: self.api_key_env,
            ca_file: self.ca_file,
            timeout_ms: self.timeout_ms.unwrap_or(DEFAULT_PROVIDER_TIMEOUT_MS),
        })
    }
}

impl ProviderFlags {
    /// Take the provider from the environment when the command line named none.
    fn take_environment(
        &mut self,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Result<(), String> {
        if self.spec.is_none()
            && let Some(value) = variable(PROVIDER_VARIABLE)
        {
            self.spec = Some(
                ProviderSpec::parse(&value)
                    .map_err(|reason| format!("{PROVIDER_VARIABLE}: {reason}"))?,
            );
            self.model = self.model.take().or_else(|| variable(MODEL_VARIABLE));
            self.api_key_env = self
                .api_key_env
                .take()
                .or_else(|| variable(API_KEY_ENV_VARIABLE));
        }
        Ok(())
    }

    /// The provider to look at, if one was named at all; unlike [`Self::finish`] the model may be missing.
    ///
    /// # Errors
    /// The environment names something that is not a provider.
    pub fn to_examine(mut self) -> Result<Option<ProviderChoice>, String> {
        self.take_environment(environment)?;
        Ok(self.spec.map(|spec| ProviderChoice {
            spec,
            model: self.model,
            api_key_env: self.api_key_env,
            ca_file: self.ca_file,
            timeout_ms: self.timeout_ms.unwrap_or(DEFAULT_PROVIDER_TIMEOUT_MS),
        }))
    }
}

fn environment(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// A checked provider choice, ready to open.
#[derive(Debug)]
pub struct ProviderChoice {
    spec: ProviderSpec,
    pub model: Option<String>,
    api_key_env: Option<String>,
    ca_file: Option<PathBuf>,
    timeout_ms: u64,
}

impl ProviderChoice {
    /// The models the endpoint says it has.
    ///
    /// # Errors
    /// Why it could not be asked, as one sentence.
    pub fn models(&self, timeout_ms: u64) -> Result<Vec<String>, String> {
        self.spec.models(
            self.api_key_env.as_deref(),
            self.ca_file.as_deref(),
            timeout_ms,
        )
    }

    /// Open the provider.
    ///
    /// # Errors
    /// The provider's own refusal, as one sentence.
    pub fn open(&self) -> Result<Box<dyn ModelProvider>, String> {
        self.spec.open(
            self.model.as_deref(),
            self.api_key_env.as_deref(),
            self.ca_file.as_deref(),
            self.timeout_ms,
        )
    }
}

/// The per-command defaults of the shared investigation flags.
#[derive(Clone, Copy, Debug)]
pub struct Defaults {
    pub max_turns: usize,
    pub max_tool_calls: usize,
    pub timeout_ms: u64,
    /// Whether the command can read a network request out of an approved plan (`agent` can;
    /// `investigate` has no approved scope to read it from, so it refuses `--ask-network`).
    pub can_ask_network: bool,
}

/// What the network flags said so far. Both flags is a contradiction that is reported once the whole
/// command line has been read, whichever came first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NetworkFlag {
    Unset,
    /// `--allow-network`: every program, from the start.
    Allow,
    /// `--ask-network`: only if the approved plan asks.
    Ask,
    Both,
}

impl NetworkFlag {
    fn with_allow(self) -> Self {
        match self {
            Self::Unset | Self::Allow => Self::Allow,
            Self::Ask | Self::Both => Self::Both,
        }
    }

    fn with_ask(self) -> Self {
        match self {
            Self::Unset | Self::Ask => Self::Ask,
            Self::Allow | Self::Both => Self::Both,
        }
    }
}

/// `--allow-host` and the one flag that qualifies it.
#[derive(Debug, Default)]
struct HostFlags {
    /// The hosts a project program may reach, and no others.
    names: Vec<String>,
    /// An allowed name may resolve to a private address.
    private_addresses: bool,
}

/// The flags every investigation-starting command takes: the project, the objective, the provider,
/// the working directory, the programs that may run, the three budgets and what those programs may
/// see and reach.
#[derive(Debug)]
pub struct StartFlags {
    pub(crate) project: Option<PathBuf>,
    objective: Option<String>,
    provider: ProviderFlags,
    workdir: PathBuf,
    allow_exec: Vec<String>,
    max_turns: usize,
    max_tool_calls: usize,
    timeout_ms: u64,
    network: NetworkFlag,
    hosts: HostFlags,
    can_ask_network: bool,
    allow_degraded: bool,
    require_hardening: bool,
    seccomp: SeccompProfile,
    expose_ro: Vec<PathBuf>,
}

/// What [`StartFlags::finish`] hands back: every field checked.
#[derive(Debug)]
pub struct Start {
    pub project: PathBuf,
    pub objective: String,
    pub provider: ProviderChoice,
    pub workdir: PathBuf,
    pub allow_exec: Vec<String>,
    pub max_turns: usize,
    pub max_tool_calls: usize,
    pub timeout_ms: u64,
    /// What the programs the command starts may see and reach; recorded with the investigation.
    pub isolation: IsolationConfig,
}

impl StartFlags {
    #[must_use]
    pub fn new(defaults: Defaults) -> Self {
        Self {
            project: None,
            objective: None,
            provider: ProviderFlags::default(),
            workdir: PathBuf::from(DEFAULT_WORKDIR),
            allow_exec: Vec::new(),
            max_turns: defaults.max_turns,
            max_tool_calls: defaults.max_tool_calls,
            timeout_ms: defaults.timeout_ms,
            network: NetworkFlag::Unset,
            hosts: HostFlags::default(),
            can_ask_network: defaults.can_ask_network,
            allow_degraded: false,
            require_hardening: false,
            seccomp: SeccompProfile::Denylist,
            expose_ro: Vec::new(),
        }
    }

    /// Consume `word` if it is one of the shared flags.
    ///
    /// # Errors
    /// A shared flag with a missing or invalid value.
    pub fn accept(&mut self, word: &str, cursor: &mut Cursor<'_>) -> Result<bool, String> {
        if self.provider.accept(word, cursor)? {
            return Ok(true);
        }
        match word {
            "--objective" => self.objective = Some(cursor.value("--objective")?),
            "--workdir" => self.workdir = PathBuf::from(cursor.value("--workdir")?),
            "--allow-exec" => self.allow_exec.push(cursor.value("--allow-exec")?),
            "--max-turns" => self.max_turns = cursor.number("--max-turns")?,
            "--max-tool-calls" => self.max_tool_calls = cursor.number("--max-tool-calls")?,
            "--timeout" => self.timeout_ms = cursor.number("--timeout")?,
            "--allow-network" => self.network = self.network.with_allow(),
            "--allow-host" => self.hosts.names.push(cursor.value("--allow-host")?),
            "--allow-private-addresses" => self.hosts.private_addresses = true,
            "--ask-network" => {
                if !self.can_ask_network {
                    return Err(
                        "--ask-network is a flag of `aporia agent`: this command has no approved plan to read a network request from"
                            .to_string(),
                    );
                }
                self.network = self.network.with_ask();
            }
            "--allow-degraded-sandbox" => self.allow_degraded = true,
            "--require-hardening" => self.require_hardening = true,
            "--seccomp-profile" => {
                self.seccomp = SeccompProfile::parse(&cursor.value("--seccomp-profile")?)?;
            }
            "--expose-ro" => self
                .expose_ro
                .push(PathBuf::from(cursor.value("--expose-ro")?)),
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The project directory, the one positional word.
    ///
    /// # Errors
    /// A second path.
    pub fn positional(&mut self, word: &str) -> Result<(), String> {
        if self.project.is_some() {
            return Err(format!("unexpected second project path `{word}`"));
        }
        self.project = Some(PathBuf::from(word));
        Ok(())
    }

    /// How long the command may take, in milliseconds.
    ///
    /// # Errors
    /// It is nothing, or more than a day.
    pub fn timeout(&self) -> Result<u64, String> {
        if self.timeout_ms == 0 || self.timeout_ms > 86_400_000 {
            return Err("--timeout must be between 1 and 86400000 milliseconds".to_string());
        }
        Ok(self.timeout_ms)
    }

    /// What the isolation flags add up to, checked against each other.
    ///
    /// # Errors
    /// One readable sentence.
    pub fn isolation(&self) -> Result<IsolationConfig, String> {
        if self.network == NetworkFlag::Both {
            return Err(
                "--allow-network and --ask-network contradict each other: one gives the network to every program, the other only if the approved plan asks for it"
                    .to_string(),
            );
        }
        if !self.hosts.names.is_empty() && self.network != NetworkFlag::Unset {
            return Err(
                "--allow-host gives programs only the hosts it names; it cannot be combined with --allow-network or --ask-network, which give the host's whole network"
                    .to_string(),
            );
        }
        if self.hosts.private_addresses && self.hosts.names.is_empty() {
            return Err(
                "--allow-private-addresses only means something with --allow-host".to_string(),
            );
        }
        let network_hosts = if self.hosts.names.is_empty() {
            None
        } else {
            let mut filter = NetworkFilter::parse(&self.hosts.names)
                .map_err(|reason| format!("--allow-host: {reason}"))?;
            // Checked now, not at the first command: a proxy variable that cannot be used is a
            // reason not to start, and the message says which variable.
            filter
                .clone()
                .with_upstream_from_env()
                .map_err(|reason| format!("--allow-host: {reason}"))?;
            if self.hosts.private_addresses {
                filter = filter.with_private_addresses();
            }
            Some(filter)
        };
        if self.allow_degraded && self.require_hardening {
            return Err(
                "--require-hardening and --allow-degraded-sandbox contradict each other: one refuses to run without the kernel layers, the other runs without any isolation"
                    .to_string(),
            );
        }
        let mut expose_read_only = Vec::new();
        let home = std::env::var_os("HOME").map(PathBuf::from);
        for path in &self.expose_ro {
            // Resolved first: a link named like a cache that points into `~/.ssh` is checked as
            // what it is, and the record names the path the command will actually see.
            let resolved = path
                .canonicalize()
                .map_err(|error| format!("--expose-ro {}: {error}", path.display()))?;
            check_exposure(&resolved, home.as_deref())
                .map_err(|reason| format!("--expose-ro {}: {reason}", path.display()))?;
            if !expose_read_only.contains(&resolved) {
                expose_read_only.push(resolved);
            }
        }
        Ok(IsolationConfig {
            mode: if self.allow_degraded {
                IsolationMode::AllowDegraded
            } else {
                IsolationMode::Enforce
            },
            network: if self.network == NetworkFlag::Allow {
                NetworkAccess::Allowed
            } else {
                NetworkAccess::Denied
            },
            ask_network: self.network == NetworkFlag::Ask,
            network_hosts,
            expose_read_only,
            require_hardening: self.require_hardening,
            seccomp: self.seccomp,
            project_dependencies: false,
            comparison: Comparison::WithOriginal,
        })
    }

    /// The cross-flag checks, in the order a bad command line is reported.
    ///
    /// # Errors
    /// One readable sentence.
    pub fn finish(self) -> Result<Start, String> {
        // Worked out before anything is moved out of `self`, and reported in their turn below.
        let (timeout_ms, isolation) = (self.timeout(), self.isolation());
        let project = self
            .project
            .ok_or_else(|| "a project directory is required".to_string())?;
        let objective = self.objective.ok_or_else(|| {
            "--objective is required: say in a sentence what to find out".to_string()
        })?;
        if objective.trim().is_empty() || objective.len() > 4096 {
            return Err("--objective must be 1 to 4096 characters".to_string());
        }
        let provider = self.provider.finish()?;
        if self.max_turns == 0 || self.max_turns > 1_000 {
            return Err("--max-turns must be between 1 and 1000".to_string());
        }
        if self.max_tool_calls == 0 || self.max_tool_calls > 10_000 {
            return Err("--max-tool-calls must be between 1 and 10000".to_string());
        }
        let timeout_ms = timeout_ms?;
        if !self.allow_exec.iter().all(|program| bare_program(program)) {
            return Err("--allow-exec takes a bare program name".to_string());
        }
        let isolation = isolation?;
        Ok(Start {
            project,
            objective,
            provider,
            workdir: self.workdir,
            allow_exec: self.allow_exec,
            max_turns: self.max_turns,
            max_tool_calls: self.max_tool_calls,
            timeout_ms,
            isolation,
        })
    }
}

/// A program name with no path separator and no space: `python`, not `./python` or `python -c`.
fn bare_program(program: &str) -> bool {
    !(program.is_empty()
        || program.contains('/')
        || program.contains('\\')
        || program.contains(' '))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_string).collect()
    }

    fn start(text: &str) -> Result<Start, String> {
        let flags = words(text);
        let mut start = StartFlags::new(Defaults {
            max_turns: 4,
            max_tool_calls: 8,
            timeout_ms: 1_000,
            can_ask_network: true,
        });
        let mut cursor = Cursor::new(&flags);
        while let Some(word) = cursor.next_word() {
            if !start.accept(word, &mut cursor)? {
                if word.starts_with("--") {
                    return Err(format!("unknown flag `{word}`"));
                }
                start.positional(word)?;
            }
        }
        start.finish()
    }

    #[test]
    fn the_environment_names_a_provider_only_when_the_command_line_does_not() {
        let environment = |name: &str| match name {
            PROVIDER_VARIABLE => Some("https://a.test/v1".to_string()),
            MODEL_VARIABLE => Some("big".to_string()),
            API_KEY_ENV_VARIABLE => Some("A_KEY".to_string()),
            _ => None,
        };
        let read = |text: &str| {
            let flags = words(text);
            let mut provider = ProviderFlags::default();
            let mut cursor = Cursor::new(&flags);
            while let Some(word) = cursor.next_word() {
                assert!(provider.accept(word, &mut cursor).unwrap());
            }
            provider
        };
        let all = read("").finish_with(environment).unwrap();
        assert_eq!(all.model.as_deref(), Some("big"));
        assert_eq!(all.api_key_env.as_deref(), Some("A_KEY"));
        let other = read("--model small").finish_with(environment).unwrap();
        assert_eq!(other.model.as_deref(), Some("small"));
        // Another endpoint: neither the model nor, above all, the key comes along.
        let elsewhere = read("--provider https://b.test/v1 --model x")
            .finish_with(environment)
            .unwrap();
        assert_eq!(elsewhere.api_key_env, None);
        assert!(
            read("--provider https://b.test/v1")
                .finish_with(environment)
                .is_err()
        );
        let missing = read("").finish_with(|_| None).unwrap_err();
        assert!(missing.contains("aporia doctor"), "{missing}");
    }

    #[test]
    fn hosts_are_a_narrow_grant_and_cannot_be_mixed_with_a_wide_one() {
        let base = "proj --objective find --provider scripted:t.json";
        let parsed = start(&format!(
            "{base} --allow-host crates.io --allow-host *.crates.io:443"
        ))
        .unwrap();
        let filter = parsed.isolation.network_hosts.expect("a filter");
        assert_eq!(
            filter.describe(),
            vec!["crates.io".to_string(), "*.crates.io".to_string()]
        );
        assert!(!filter.allow_private_addresses);
        assert_eq!(parsed.isolation.network, NetworkAccess::Denied);
        let private = start(&format!(
            "{base} --allow-host crates.io --allow-private-addresses"
        ))
        .unwrap();
        assert!(
            private
                .isolation
                .network_hosts
                .expect("filter")
                .allow_private_addresses
        );
        for wide in ["--allow-network", "--ask-network"] {
            let error = start(&format!("{base} --allow-host crates.io {wide}")).unwrap_err();
            assert!(error.contains("cannot be combined"), "{error}");
        }
        assert!(
            start(&format!("{base} --allow-private-addresses"))
                .unwrap_err()
                .contains("--allow-host")
        );
        for bad in ["localhost", "[::1]", "a*.com", "example.com:0"] {
            let error = start(&format!("{base} --allow-host {bad}")).unwrap_err();
            assert!(error.starts_with("--allow-host:"), "{error}");
        }
        assert!(start(base).unwrap().isolation.network_hosts.is_none());
    }

    #[test]
    fn a_preset_is_a_word_for_the_hosts_of_a_registry() {
        let base = "proj --objective find --provider scripted:t.json";
        let parsed = start(&format!(
            "{base} --allow-host @rust --allow-host example.org"
        ))
        .unwrap();
        assert_eq!(
            parsed.isolation.network_hosts.expect("filter").describe(),
            vec![
                "index.crates.io".to_string(),
                "static.crates.io".to_string(),
                "example.org".to_string()
            ]
        );
        let error = start(&format!("{base} --allow-host @ruby")).unwrap_err();
        assert!(
            error.contains("not a preset") && error.contains("rust, python, node, go"),
            "{error}"
        );
    }

    #[test]
    fn a_complete_command_line_parses_with_the_callers_defaults() {
        let parsed = start("proj --objective find --provider scripted:t.json").unwrap();
        assert_eq!(
            (parsed.max_turns, parsed.max_tool_calls, parsed.timeout_ms),
            (4, 8, 1_000)
        );
        assert_eq!(parsed.workdir, PathBuf::from(DEFAULT_WORKDIR));
    }

    #[test]
    fn asking_for_the_network_is_a_ceiling_that_excludes_the_blanket_grant() {
        let base = "proj --objective find --provider scripted:t.json";
        let asking = start(&format!("{base} --ask-network")).unwrap();
        assert!(asking.isolation.ask_network);
        // A ceiling grants nothing by itself: the blanket setting stays denied.
        assert_eq!(asking.isolation.network, NetworkAccess::Denied);
        assert!(!start(base).unwrap().isolation.ask_network);
        assert!(
            start(&format!("{base} --ask-network --allow-network"))
                .unwrap_err()
                .contains("contradict")
        );
    }

    #[test]
    fn a_command_with_no_approved_plan_refuses_to_ask_for_the_network() {
        let mut flags = StartFlags::new(Defaults {
            max_turns: 4,
            max_tool_calls: 8,
            timeout_ms: 1_000,
            can_ask_network: false,
        });
        let words = words("--ask-network");
        let mut cursor = Cursor::new(&words);
        let word = cursor.next_word().unwrap();
        let error = flags.accept(word, &mut cursor).unwrap_err();
        assert!(error.contains("aporia agent"), "{error}");
    }

    #[test]
    fn the_budgets_are_range_checked_for_every_command() {
        let base = "proj --objective find --provider scripted:t.json";
        for (flag, message) in [
            ("--max-turns 0", "--max-turns must be between 1 and 1000"),
            ("--max-turns 1001", "--max-turns must be between 1 and 1000"),
            (
                "--max-tool-calls 0",
                "--max-tool-calls must be between 1 and 10000",
            ),
            (
                "--timeout 0",
                "--timeout must be between 1 and 86400000 milliseconds",
            ),
        ] {
            assert_eq!(start(&format!("{base} {flag}")).unwrap_err(), message);
        }
    }

    #[test]
    fn refusals_are_one_sentence() {
        let base = "--objective find --provider scripted:t.json";
        assert_eq!(start(base).unwrap_err(), "a project directory is required");
        assert_eq!(
            start("proj --provider scripted:t.json").unwrap_err(),
            "--objective is required: say in a sentence what to find out"
        );
        assert!(
            start("proj --objective x")
                .unwrap_err()
                .starts_with("--provider is required")
        );
        assert_eq!(
            start(&format!("a b {base}")).unwrap_err(),
            "unexpected second project path `b`"
        );
        assert_eq!(
            start(&format!("a {base} --nope")).unwrap_err(),
            "unknown flag `--nope`"
        );
        assert_eq!(
            start(&format!("a {base} --max-turns")).unwrap_err(),
            "--max-turns needs a value"
        );
        assert_eq!(
            start(&format!("a {base} --max-turns x")).unwrap_err(),
            "--max-turns needs a number"
        );
        assert_eq!(
            start(&format!("a {base} --allow-exec ./python")).unwrap_err(),
            "--allow-exec takes a bare program name"
        );
        assert_eq!(
            start(&format!("a {base} --provider-timeout 0")).unwrap_err(),
            "--provider-timeout must be between 1 and 3600000 milliseconds"
        );
    }
}
