//! `aporia investigate` — the agent workflow, with the instrument as a tool.
//!
//! The CLI owns words, permissions and exit statuses. It does not plan, execute or interpret; that
//! is `aporia-agent`. The provider is chosen here because a provider is configuration, not product
//! logic, and the instrument path is this executable because `instrument_run` is meant to be the
//! same binary a person would run.

use crate::flags::{Cursor, Defaults, Start, StartFlags};
use crate::refuse::{refuse, unknown_flag};
use crate::run::Exit;
use aporia_agent::{AgentError, Approve, Outcome, RunConfig, Severity, run, verify_record};
use std::io::{IsTerminal, Write};

const DEFAULT_MAX_TURNS: usize = 16;
const DEFAULT_MAX_TOOL_CALLS: usize = 32;
const DEFAULT_TOTAL_TIMEOUT_MS: u64 = 300_000;

fn usage() -> &'static str {
    "usage: aporia investigate <project-dir> --objective TEXT --provider PROVIDER\n\
     \x20   [--model NAME] [--api-key-env VAR] [--ca-file FILE] [--workdir DIR] [--approve]\n\
     \x20   [--allow-exec PROGRAM]... [--max-turns N] [--max-tool-calls N] [--timeout MS]\n\
     \x20   [--provider-timeout MS] [--allow-network] [--allow-degraded-sandbox] [--require-hardening] [--seccomp-profile denylist|allowlist] [--expose-ro DIR]...\n\
     \x20   (a compatibility command: `aporia agent` is the workbench and takes the same flags)\n\
     \x20   inspect a project, propose an evidence-backed plan, and run the approved tasks in a\n\
     \x20   sandbox copy. PROVIDER is `scripted:<transcript.json>`, `http://host:port/v1` or\n\
     \x20   `https://host/v1` (with --model; HTTPS also takes --api-key-env and --ca-file). The plan is printed and refused unless --approve is given or stdin\n\
     \x20   is a terminal. --allow-exec names a program an exec task may run; with none, exec\n\
     \x20   tasks are rejected. The source is read; all execution happens in the copy, in a private view\n\
     \x20   (see `aporia agent help`): without it a program is not run unless --allow-degraded-sandbox.\n\
     \x20 investigate report <investigation-dir>\n\
     \x20   verify a finished record and print its report without executing anything\n\
     \x20 help | --help                  this text\n\
     exit: 0 completed without a critical/high finding, 1 completed with one,\n\
     \x20     2 usage, 3 project or sandbox unusable, 5 record integrity failure,\n\
     \x20     10 plan refused, 11 provider failure, 12 budget exhausted (record incomplete),\n\
     \x20     13 the record could not be written\n"
}

struct Args {
    start: Start,
    approve: bool,
}

/// The command. `out` is for progress and reports, `err` for refusals.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    // Plans and reports hold text a model wrote; none of it may drive the terminal.
    let (mut out, mut err) = (
        crate::terminal::Plain::new(out),
        crate::terminal::Plain::new(err),
    );
    let (out, err): (&mut dyn Write, &mut dyn Write) = (&mut out, &mut err);
    if flags.first().map(String::as_str) == Some("report") {
        return report_command(&flags[1..], out, err);
    }
    if crate::run::help_requested(flags) {
        let _ = write!(out, "{}", usage());
        return Exit::Clean;
    }
    let args = match parse(flags) {
        Ok(args) => args,
        Err(reason) => {
            refuse(err, "aporia investigate", &reason);
            return Exit::Usage;
        }
    };

    let start = args.start;
    let provider = match start.provider.open() {
        Ok(provider) => provider,
        Err(error) => {
            let _ = writeln!(err, "aporia investigate: {error}");
            return Exit::Provider;
        }
    };

    let approve = if args.approve {
        Approve::Flag
    } else if std::io::stdin().is_terminal() {
        Approve::Interactive
    } else {
        Approve::Never
    };
    let instrument = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            let _ = writeln!(
                err,
                "aporia investigate: cannot find this executable for the instrument: {error}"
            );
            return Exit::Input;
        }
    };
    crate::records::hide_from_git(&start.workdir);
    let config = RunConfig {
        source: start.project,
        objective: start.objective,
        provider,
        approve,
        allow_exec: start.allow_exec,
        max_turns: start.max_turns,
        max_tool_calls: start.max_tool_calls,
        total_timeout_ms: start.timeout_ms,
        workdir: start.workdir,
        instrument,
        isolation: start.isolation.clone(),
    };
    match run(config, out) {
        Ok(report) => {
            let _ = writeln!(
                out,
                "\noutcome {}; report {}",
                report.outcome.as_str(),
                shown(&report.root.join("report.md"))
            );
            exit_for(report.outcome, &report.findings)
        }
        Err(error) => {
            let _ = writeln!(err, "aporia investigate: {error}");
            match error {
                AgentError::Input(_) | AgentError::Sandbox(_) => Exit::Input,
                AgentError::Record(_) => Exit::Record,
            }
        }
    }
}

fn exit_for(outcome: Outcome, findings: &[aporia_agent::Finding]) -> Exit {
    match outcome {
        Outcome::Completed => {
            if findings
                .iter()
                .any(|finding| matches!(finding.severity, Severity::Critical | Severity::High))
            {
                Exit::Suspicious
            } else {
                Exit::Clean
            }
        }
        Outcome::NoPlan => Exit::Clean,
        Outcome::Refused => Exit::Refused,
        Outcome::Failed => Exit::Provider,
        Outcome::BudgetExhausted => Exit::Budget,
    }
}

fn report_command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    if crate::run::help_requested(flags) {
        let _ = write!(out, "{}", usage());
        return Exit::Clean;
    }
    let positional: Vec<&String> = flags.iter().filter(|arg| !arg.starts_with("--")).collect();
    if positional.len() != 1 || flags.len() != positional.len() {
        let _ = writeln!(
            err,
            "aporia investigate report: expected exactly one directory"
        );
        return Exit::Usage;
    }
    match verify_record(std::path::Path::new(positional[0])) {
        Ok(summary) => {
            let _ = writeln!(out, "investigation {}", positional[0]);
            let _ = writeln!(out, "outcome {}", summary.outcome);
            let _ = writeln!(out, "provider {}", summary.provider);
            let _ = writeln!(
                out,
                "journal {} events, head {}",
                summary.events, summary.head
            );
            let report = std::path::Path::new(positional[0]).join("report.md");
            match std::fs::read_to_string(&report) {
                Ok(text) => {
                    let _ = writeln!(out, "\n{text}");
                    Exit::Clean
                }
                Err(error) => {
                    let _ = writeln!(
                        err,
                        "aporia investigate report: cannot read {}: {error}",
                        report.display()
                    );
                    Exit::Integrity
                }
            }
        }
        Err(error) => {
            let _ = writeln!(err, "aporia investigate report: {error}");
            Exit::Integrity
        }
    }
}

fn shown(path: &std::path::Path) -> String {
    let text = path.display().to_string();
    text.strip_prefix(r"\\?\")
        .map_or(text.clone(), str::to_string)
}

fn parse(flags: &[String]) -> Result<Args, String> {
    let mut start = StartFlags::new(Defaults {
        max_turns: DEFAULT_MAX_TURNS,
        max_tool_calls: DEFAULT_MAX_TOOL_CALLS,
        timeout_ms: DEFAULT_TOTAL_TIMEOUT_MS,
        can_ask_network: false,
    });
    let mut approve = false;
    let mut cursor = Cursor::new(flags);
    while let Some(word) = cursor.next_word() {
        if word == "--approve" {
            approve = true;
        } else if !start.accept(word, &mut cursor)? {
            if word.starts_with("--") {
                return Err(unknown_flag(word, usage()));
            }
            start.positional(word)?;
        }
    }
    Ok(Args {
        start: start.finish()?,
        approve,
    })
}
