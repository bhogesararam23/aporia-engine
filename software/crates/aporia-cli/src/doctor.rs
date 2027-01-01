//! `aporia doctor`: is this machine ready to run an investigation?
//!
//! It finds out by doing. A toolchain counts when it ran inside the same private view a plan's programs
//! run in, and a model counts when it answered with a tool call, because a server that chats fluently and
//! never calls a tool looks healthy and gets nowhere.

use crate::flags::{Cursor, ProviderChoice, ProviderFlags};
use crate::refuse::{refuse, unknown_flag};
use crate::run::Exit;
use crate::terminal::{Plain, line};
use aporia_agent::isolation::{IsolationConfig, IsolationSettings, Role};
use aporia_agent::{Message, ModelRequest, ProviderSpec, ToolSchema};
use aporia_proof::machine::Measured;
use aporia_sandbox::{ExecSpec, ExecStatus, ResourceLimits, exec_in, minimal_environment};
use aporia_store::Json;
use std::io::Write;
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: aporia doctor [--provider PROVIDER] [--model NAME] [--api-key-env VAR]
                     [--ca-file FILE] [--provider-timeout MS]
  Check that this machine can run an investigation: the private view programs run in, the toolchains
  that work inside it, and the model. Without --provider (or APORIA_PROVIDER) it looks for a model
  server on this machine. With --model it asks that model for one tool call.
  exit: 0 ready, 2 usage, 3 something an investigation needs is missing
";

/// Programs a project is likely to need, with the argument that makes each say its version.
const TOOLCHAINS: [(&str, &str); 8] = [
    ("python3", "--version"),
    ("python", "--version"),
    ("node", "--version"),
    ("cargo", "--version"),
    ("go", "version"),
    ("cc", "--version"),
    ("make", "--version"),
    ("git", "--version"),
];

/// Where the usual local servers listen.
const LOCAL_SERVERS: [(&str, &str); 4] = [
    ("Ollama", "http://127.0.0.1:11434/v1"),
    ("LM Studio", "http://127.0.0.1:1234/v1"),
    ("llama.cpp", "http://127.0.0.1:8080/v1"),
    ("vLLM", "http://127.0.0.1:8000/v1"),
];

const LOCAL_TIMEOUT_MS: u64 = 1_500;
const LIST_TIMEOUT_MS: u64 = 15_000;
const PROGRAM_TIMEOUT_MS: u64 = 20_000;
/// How many model names are printed before the rest are only counted.
const SHOWN_MODELS: usize = 8;

/// The command.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    // A server's model names and a program's version line are somebody else's text.
    let (mut out, mut err) = (Plain::new(out), Plain::new(err));
    let (out, err): (&mut dyn Write, &mut dyn Write) = (&mut out, &mut err);
    if crate::run::help_requested(flags) {
        let _ = write!(out, "{USAGE}");
        return Exit::Clean;
    }
    let provider = match parse(flags) {
        Ok(provider) => provider,
        Err(reason) => {
            refuse(err, "aporia doctor", &reason);
            return Exit::Usage;
        }
    };
    let _ = writeln!(
        out,
        "aporia {} on {} {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    let programs = match Bench::new() {
        Ok(bench) => check_programs(&bench, out),
        Err(reason) => {
            let _ = writeln!(out, "\nprograms\n  no     {reason}");
            None
        }
    };
    check_library(out, &aporia_proof::machine::measure());
    let model = match &provider {
        Some(choice) => check_provider(choice, out),
        None => look_for_servers(out),
    };
    let _ = writeln!(out);
    let Some(program) = programs else {
        let _ = writeln!(out, "not ready: no toolchain runs in the private view.");
        return Exit::Input;
    };
    match model {
        Model::Works => {
            let named = if flags.iter().any(|flag| flag == "--provider") {
                " with the same --provider and --model"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "ready. In a project{named}:\n  aporia agent . --objective \"what to find out\" --allow-exec {program} --allow-write"
            );
            Exit::Clean
        }
        Model::NotChosen => {
            let _ = writeln!(out, "nearly ready: choose one of the models above.");
            Exit::Input
        }
        Model::Unusable => {
            let _ = writeln!(
                out,
                "not ready: no model to work with. `aporia demo` runs without one."
            );
            Exit::Input
        }
    }
}

/// What the look at the model side came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Model {
    /// It answered with a tool call.
    Works,
    /// A server answered, and no model was named.
    NotChosen,
    Unusable,
}

fn parse(flags: &[String]) -> Result<Option<ProviderChoice>, String> {
    let mut provider = ProviderFlags::default();
    let mut cursor = Cursor::new(flags);
    while let Some(word) = cursor.next_word() {
        if !provider.accept(word, &mut cursor)? {
            return Err(unknown_flag(word, USAGE));
        }
    }
    provider.to_examine()
}

/// A place to run a program exactly as an investigation would, removed afterwards.
#[derive(Debug)]
pub struct Bench {
    root: PathBuf,
    instrument: PathBuf,
}

impl Bench {
    /// # Errors
    /// There is nowhere to work, or this executable cannot be found.
    pub fn new() -> Result<Self, String> {
        let instrument = std::env::current_exe()
            .map_err(|error| format!("cannot find this executable: {error}"))?;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let root =
            std::env::temp_dir().join(format!("aporia-doctor-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(root.join("workspace"))
            .map_err(|error| format!("cannot create {}: {error}", root.display()))?;
        Ok(Self { root, instrument })
    }

    /// Run `argv` in the private view: the first line it printed, or why it did not work.
    ///
    /// # Errors
    /// One line: the view could not be built, or the program did not start, finish or succeed in it.
    pub fn run(&self, argv: &[&str], config: IsolationConfig) -> Result<String, String> {
        let workspace = self.root.join("workspace");
        let policy = IsolationSettings::new(config, &self.root).policy(
            Role::Project,
            &workspace,
            &workspace,
            &self.instrument,
            None,
        )?;
        let spec = ExecSpec::new(argv.iter().map(ToString::to_string).collect())
            .with_timeout(PROGRAM_TIMEOUT_MS)
            .with_limits(
                ResourceLimits::standard(PROGRAM_TIMEOUT_MS),
                &self.instrument,
            )
            .with_env_allowlist(minimal_environment())
            .with_isolation(policy, &self.instrument);
        let outcome = exec_in(&workspace, &spec);
        let said = |text: &str| line(text.lines().next().unwrap_or("").trim());
        match outcome.status {
            ExecStatus::Completed if outcome.exit_code == Some(0) => {
                Ok(if outcome.stdout.text.trim().is_empty() {
                    said(&outcome.stderr.text)
                } else {
                    said(&outcome.stdout.text)
                })
            }
            ExecStatus::Completed => Err(format!(
                "{}: {}",
                outcome.ended_by(),
                said(&outcome.stderr.text)
            )),
            ExecStatus::LaunchFailed(reason) => Err(line(&reason)),
            ExecStatus::Timeout | ExecStatus::Cancelled => {
                Err(format!("did not finish within {PROGRAM_TIMEOUT_MS} ms"))
            }
        }
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Whether `name` is on the PATH, without running it.
fn on_path(name: &str) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).any(|directory| {
        directory
            .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
            .is_file()
    })
}

/// Say which toolchains run in the private view. Returns the first one that does.
fn check_programs(bench: &Bench, out: &mut dyn Write) -> Option<&'static str> {
    let _ = writeln!(out, "\nprograms, run in the private view");
    let mut first = None;
    let mut missing = Vec::new();
    let mut failed = false;
    for (name, argument) in TOOLCHAINS {
        if !on_path(name) {
            missing.push(name);
            continue;
        }
        match bench.run(&[name, argument], IsolationConfig::default()) {
            Ok(version) => {
                first = first.or(Some(name));
                let _ = writeln!(out, "  ok     {name}: {version}");
            }
            Err(reason) => {
                failed = true;
                let _ = writeln!(out, "  no     {name}: {reason}");
            }
        }
    }
    if !missing.is_empty() {
        let _ = writeln!(out, "  -      not installed: {}", missing.join(", "));
    }
    if failed && first.is_none() {
        let _ = writeln!(out, "  {VIEW_ADVICE}");
    }
    first
}

/// Say whether this machine's `exp`, `sin` and the like are as good as the proofs about binary64 assume. It does not
/// change the status: nothing but those proofs depends on it.
fn check_library(out: &mut dyn Write, all: &[Measured]) {
    let _ = writeln!(out, "\nexp, sin and the like, against true values");
    let wrong: Vec<&Measured> = all.iter().filter(|m| m.beyond > 0).collect();
    if wrong.is_empty() {
        let worst = all.iter().map(|m| m.worst).fold(0.0, f64::max);
        let places = all.iter().map(|m| m.tried).sum::<usize>();
        let _ = writeln!(
            out,
            "  ok     {} functions at {places} places: off by {worst:.2} units in the last place at most, of {} that proofs allow",
            all.len(),
            aporia_proof::LIBRARY_ULPS
        );
    }
    for m in wrong {
        let _ = writeln!(
            out,
            "  no     {} is off by {:.1} units in the last place at {:e}, {} of {} places: a proof about binary64 that \
             uses it does not hold on this machine",
            m.name, m.worst, m.at.0, m.beyond, m.tried
        );
    }
}

/// What to do on a machine that cannot build the view.
pub const VIEW_ADVICE: &str = if cfg!(target_os = "linux") {
    "The view needs unprivileged user namespaces. Ubuntu 24.04 restricts them; an administrator can \
     allow them with `sysctl -w kernel.apparmor_restrict_unprivileged_userns=0`. Otherwise \
     --allow-degraded-sandbox runs programs with resource limits only: use it for projects you trust."
} else {
    "--allow-degraded-sandbox runs programs with resource limits only: use it for projects you trust."
};

/// Look at the provider that was named.
fn check_provider(choice: &ProviderChoice, out: &mut dyn Write) -> Model {
    let _ = writeln!(out, "\nmodel");
    let listed = choice.models(LIST_TIMEOUT_MS);
    match &listed {
        Ok(models) if models.is_empty() => {
            let _ = writeln!(out, "  -      the server lists no models");
        }
        Ok(models) => {
            let _ = writeln!(out, "  ok     the server has {}", shown(models));
        }
        // Not every endpoint serves the list, so this decides nothing when a model was named.
        Err(reason) => {
            let _ = writeln!(out, "  no     the model list: {}", line(reason));
        }
    }
    let Some(model) = &choice.model else {
        let _ = writeln!(out, "  -      no model was chosen: name one with --model");
        return match listed {
            Ok(models) if !models.is_empty() => Model::NotChosen,
            _ => Model::Unusable,
        };
    };
    match ask_for_a_call(choice) {
        Ok(seconds) => {
            let _ = writeln!(
                out,
                "  ok     {} answered with a tool call in {seconds:.1} s",
                line(model)
            );
            Model::Works
        }
        Err(reason) => {
            let _ = writeln!(out, "  no     {}: {}", line(model), line(&reason));
            Model::Unusable
        }
    }
}

/// Ask the model to call a tool, and time it.
fn ask_for_a_call(choice: &ProviderChoice) -> Result<f64, String> {
    let parameters = Json::parse(
        r#"{"type":"object","properties":{"word":{"type":"string"}},"required":["word"]}"#,
    )
    .map_err(|error| error.to_string())?;
    let request = ModelRequest {
        messages: vec![Message::user(
            "Call the tool `ready` with the word \"yes\". Do not write anything else.",
        )],
        tools: vec![ToolSchema {
            name: "ready".to_string(),
            description: "Say that tool calls work.".to_string(),
            parameters,
        }],
    };
    let started = std::time::Instant::now();
    let response = choice
        .open()?
        .complete(&request)
        .map_err(|error| error.to_string())?;
    if response.tool_calls.iter().any(|call| call.name == "ready") {
        return Ok(started.elapsed().as_secs_f64());
    }
    let said: String = response
        .content
        .unwrap_or_default()
        .chars()
        .take(80)
        .collect();
    Err(format!(
        "it answered without calling the tool it was asked to call (\"{said}\"). An investigation is made of tool calls: use a model that supports them, and a server set up for that model's format (llama.cpp needs --jinja)"
    ))
}

/// Look for a model server on this machine. It is never enough by itself: a model has to be chosen.
fn look_for_servers(out: &mut dyn Write) -> Model {
    let _ = writeln!(out, "\nmodel servers on this machine");
    let answers: Vec<_> = std::thread::scope(|scope| {
        let asked: Vec<_> = LOCAL_SERVERS
            .iter()
            .map(|(name, url)| {
                scope.spawn(move || {
                    let models =
                        ProviderSpec::Http((*url).to_string()).models(None, None, LOCAL_TIMEOUT_MS);
                    (*name, *url, models)
                })
            })
            .collect();
        asked
            .into_iter()
            .filter_map(|thread| thread.join().ok())
            .collect()
    });
    let mut found = Model::Unusable;
    for (name, url, models) in answers {
        if let Ok(models) = models {
            if !models.is_empty() {
                found = Model::NotChosen;
            }
            let _ = writeln!(
                out,
                "  ok     {url} (where {name} usually listens) has {}",
                shown(&models)
            );
            if let Some(model) = models.first() {
                let _ = writeln!(
                    out,
                    "         try: aporia doctor --provider {url} --model {}",
                    line(model)
                );
            }
        }
    }
    if found == Model::Unusable {
        let _ = writeln!(
            out,
            "  -      none found. Start one (Ollama, LM Studio, llama.cpp), or name an endpoint:\n         aporia doctor --provider https://HOST/v1 --model NAME --api-key-env VARIABLE"
        );
    }
    found
}

fn shown(models: &[String]) -> String {
    if models.is_empty() {
        return "no models".to_string();
    }
    let names: Vec<String> = models
        .iter()
        .take(SHOWN_MODELS)
        .map(|name| line(name))
        .collect();
    let more = models.len().saturating_sub(SHOWN_MODELS);
    if more == 0 {
        names.join(", ")
    } else {
        format!("{} and {more} more", names.join(", "))
    }
}

/// Whether the interpreter `name` can be used by a demonstration, and why not.
///
/// # Errors
/// What went wrong when it was run in the view `config` describes.
pub fn usable(bench: &Bench, name: &str, config: IsolationConfig) -> Result<(), String> {
    if !on_path(name) {
        return Err(format!("{name} is not installed"));
    }
    bench
        .run(&[name, "--version"], config)
        .map(drop)
        .map_err(|reason| format!("{name}: {reason}"))
}

/// Keep `path` out of messages a reader would have to decode on Windows.
#[must_use]
pub fn shown_path(path: &Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_string()
}

#[cfg(test)]
mod tests {
    use super::{Measured, check_library};

    fn said(all: &[Measured]) -> String {
        let mut out = Vec::new();
        check_library(&mut out, all);
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn a_library_that_is_wrong_is_said_to_be() {
        let good = Measured {
            name: "exp",
            tried: 700,
            beyond: 0,
            worst: 0.51,
            at: (1.0, 0.0),
        };
        assert!(
            said(std::slice::from_ref(&good))
                .contains("ok     1 functions at 700 places: off by 0.51")
        );
        let bad = Measured {
            name: "sin",
            beyond: 3,
            worst: 41.0,
            ..good.clone()
        };
        let text = said(&[good, bad]);
        assert!(text.contains("no     sin is off by 41.0"), "{text}");
        assert!(!text.contains("ok     "), "{text}");
    }
}
