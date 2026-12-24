//! The session: the loop that drives the engine, and what a person can say to it.

use crate::approval::{ask_approval, render_approval};
use crate::run::Exit;
use crate::terminal::line;
use aporia_agent::engine::{Controller, Engine, EngineEvent, Outcome, Wait};
use aporia_agent::scope::{ApprovalRequest, Decision};
use aporia_bench::outln;
use std::io::{BufRead, Write};

/// The controller that never decides: the person does, at the prompt.
pub struct Interactive;

impl Controller for Interactive {
    fn decide(&mut self, _request: &ApprovalRequest) -> Option<Decision> {
        None
    }

    fn event(&mut self, event: &EngineEvent) {
        render_event(event);
    }
}

/// The controller for `--batch`: it pauses at every approval so the batch loop can render the
/// request through the conversation writer and then grant it. The ceilings still bind: an
/// approval outside them is refused by the engine, not by this controller.
pub struct ApproveAll;

impl Controller for ApproveAll {
    fn decide(&mut self, _request: &ApprovalRequest) -> Option<Decision> {
        None
    }

    fn event(&mut self, event: &EngineEvent) {
        render_event(event);
    }
}

/// Drive the engine, answering approvals as they come.
pub fn run_session(
    engine: &mut Engine,
    out: &mut dyn Write,
    err: &mut dyn Write,
    batch: bool,
) -> Exit {
    if batch {
        return run_batch(engine, out, err);
    }
    loop {
        match engine.step() {
            Ok(aporia_agent::engine::Step::Turn) => {
                if let Some(exit) = conversation(engine, out, err) {
                    return exit;
                }
            }
            Ok(aporia_agent::engine::Step::Approval(request)) => {
                render_approval(out, &request.title, &request.detail);
                let decision = ask_approval(out, err).unwrap_or(Decision::Refuse);
                if let Err(error) = engine.decide(decision) {
                    let _ = writeln!(err, "aporia agent: {error}");
                    return Exit::Record;
                }
            }
            Ok(aporia_agent::engine::Step::Finished(outcome)) => {
                let _ = writeln!(out, "\ninvestigation {}", outcome.as_str());
                render_check(out, engine);
                if let (Outcome::Failed, Some(reason)) = (outcome, engine.failure()) {
                    render_failure(err, engine, reason);
                }
                return exit_for(outcome, engine);
            }
            Err(error) => {
                let _ = writeln!(err, "aporia agent: {error}");
                return Exit::Record;
            }
        }
    }
}

/// The batch path: the controller approves what the ceilings allow, and the loop runs to the end.
fn run_batch(engine: &mut Engine, out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    loop {
        match engine.resume() {
            Ok(Wait::Approval(request)) => {
                render_approval(out, &request.title, &request.detail);
                if let Err(error) = engine.decide(Decision::Approve) {
                    let _ = writeln!(err, "aporia agent: {error}");
                    return Exit::Record;
                }
            }
            Ok(Wait::Done(outcome)) => {
                let _ = writeln!(out, "\ninvestigation {}", outcome.as_str());
                render_check(out, engine);
                if let (Outcome::Failed, Some(reason)) = (outcome, engine.failure()) {
                    render_failure(err, engine, reason);
                }
                return exit_for(outcome, engine);
            }
            Err(error) => {
                let _ = writeln!(err, "aporia agent: {error}");
                return Exit::Record;
            }
        }
    }
}

/// The changes the investigation made in the workspace, as the person reads them.
#[must_use]
pub fn render_changes(investigation: &aporia_agent::investigation::Investigation) -> String {
    use std::fmt::Write as _;
    if investigation.changes.is_empty() {
        return "no changes have been made to the workspace yet\n".to_string();
    }
    let mut out = String::new();
    for change in &investigation.changes {
        let short = |digest: &Option<String>| {
            digest.as_deref().map_or_else(
                || "absent".to_string(),
                |text| text.chars().take(12).collect(),
            )
        };
        let _ = writeln!(
            out,
            "{} ({}): {} -> {}",
            line(&change.path),
            change.kind.as_str(),
            short(&change.before),
            short(&change.after)
        );
    }
    let _ = writeln!(
        out,
        "checked by the host: {}",
        investigation.change_check().describe()
    );
    out
}

/// Why the investigation stopped, and how to go on when there is anything left to go on with.
fn render_failure(err: &mut dyn Write, engine: &Engine, reason: &str) {
    let _ = writeln!(err, "aporia agent: {reason}");
    let record = engine.record_root().display();
    if engine.can_go_on() {
        let _ = writeln!(
            err,
            "nothing is lost; continue with: aporia agent resume {record} --provider PROVIDER"
        );
    } else {
        let _ = writeln!(
            err,
            "the turn or tool-call budget is used up, so it cannot be continued; the record is {record}"
        );
    }
}

/// What the host can say about the changes, printed as the investigation ends and before anyone reads the
/// model's own summary of them.
fn render_check(out: &mut dyn Write, engine: &Engine) {
    if !engine.investigation().changes.is_empty() {
        let _ = writeln!(
            out,
            "changes, checked by the host: {}",
            engine.investigation().change_check().describe()
        );
    }
}

fn render_event(event: &EngineEvent) {
    match event {
        EngineEvent::Tool {
            name, ok, detail, ..
        } => {
            let mark = if *ok { "ok" } else { "failed" };
            let first = detail.lines().next().unwrap_or("");
            outln!("  [{mark}] {}: {}", line(name), line(first));
        }
        EngineEvent::PlanProposed { version } => {
            outln!("  plan version {version} was proposed");
        }
        EngineEvent::Experiment { id, status } => {
            outln!("  experiment {id} is {status}");
        }
        _ => {}
    }
}

/// The conversation: the person may speak, or use a command.
fn conversation(engine: &mut Engine, out: &mut dyn Write, err: &mut dyn Write) -> Option<Exit> {
    let stdin = std::io::stdin();
    let mut line = String::new();
    loop {
        let _ = write!(out, "\n> ");
        let _ = out.flush();
        line.clear();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => return Some(Exit::Clean),
            Ok(_) => {}
            Err(error) => {
                let _ = writeln!(err, "aporia agent: cannot read: {error}");
                return Some(Exit::Input);
            }
        }
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        if let Some(command) = text.strip_prefix('/') {
            if let Some(exit) = conversation_command(engine, command, out, err) {
                return Some(exit);
            }
            continue;
        }
        if let Err(error) = engine.say(text.to_string()) {
            let _ = writeln!(err, "aporia agent: {error}");
            return Some(Exit::Record);
        }
        return None;
    }
}

/// One `/command`. `Some(exit)` means the conversation is over.
fn conversation_command(
    engine: &mut Engine,
    command: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<Exit> {
    match command {
        "help" => {
            let _ = write!(out, "{}", commands_help());
        }
        "quit" | "exit" => return Some(Exit::Clean),
        "cancel" => {
            engine.cancel();
            let _ = writeln!(out, "the investigation will stop at the next opportunity");
        }
        "pause" => {
            if let Err(error) = engine.pause() {
                let _ = writeln!(err, "aporia agent: {error}");
                return Some(Exit::Record);
            }
            let _ = writeln!(
                out,
                "paused; continue with: aporia agent resume {} --provider PROVIDER",
                engine.record_root().display()
            );
            return Some(Exit::Clean);
        }
        "approve" | "deny" | "save" => {
            let _ = writeln!(out, "`{command}` has nothing to do at this moment");
        }
        other => {
            if !show_state(engine, other, out) {
                let _ = writeln!(err, "aporia agent: unknown command `/{other}`; try /help");
            }
        }
    }
    None
}

/// The commands that show the investigation's state. Returns whether the command was recognized.
fn show_state(engine: &Engine, command: &str, out: &mut dyn Write) -> bool {
    match command {
        "status" => {
            let _ = writeln!(
                out,
                "status {}, phase {}, tools: {}",
                engine.status().as_str(),
                engine.phase().as_str(),
                engine.tool_names().join(", ")
            );
        }
        "plan" => {
            let investigation = engine.investigation();
            if let Some(revision) = investigation.approved_revision() {
                let _ = writeln!(
                    out,
                    "approved plan version {} with {} gaps and {} tasks",
                    revision.version,
                    revision.proposal.gaps.len(),
                    revision.proposal.tasks.len()
                );
            } else {
                let _ = writeln!(out, "no plan has been approved yet");
            }
        }
        "gaps" => {
            let investigation = engine.investigation();
            for revision in &investigation.revisions {
                for gap in &revision.proposal.gaps {
                    let _ = writeln!(
                        out,
                        "{} [{}] {} (evidence: {})",
                        line(&gap.id),
                        gap.priority.as_str(),
                        line(&gap.title),
                        gap.evidence.join(", ")
                    );
                }
            }
        }
        "tools" => {
            for name in engine.tool_names() {
                let _ = writeln!(out, "{name}");
            }
        }
        "experiments" => {
            let investigation = engine.investigation();
            for experiment in investigation.ranked_experiments() {
                let _ = writeln!(
                    out,
                    "{} [{}] {} — {}",
                    experiment.id,
                    experiment.status.as_str(),
                    experiment.priority,
                    line(&experiment.title)
                );
            }
        }
        "changes" => {
            let _ = write!(out, "{}", render_changes(engine.investigation()));
        }
        "findings" => {
            let investigation = engine.investigation();
            if investigation.findings.is_empty() {
                let _ = writeln!(out, "no findings have been recorded yet");
            }
            for finding in &investigation.findings {
                let _ = writeln!(
                    out,
                    "[{} / {}] {} (evidence: {})",
                    finding.kind.as_str(),
                    finding.severity.as_str(),
                    line(&finding.text),
                    finding.evidence.join(", ")
                );
            }
        }
        _ => return false,
    }
    true
}

fn commands_help() -> &'static str {
    "/help        this text\n\
     /status      what the investigation is doing now\n\
     /plan        the approved plan, if there is one\n\
     /gaps        the gaps the investigation has found\n\
     /tools       the tools available in this session\n\
     /experiments the improvement backlog\n\
     /findings    the findings recorded so far\n\
     /changes     the changes made in the workspace\n\
     /cancel      stop at the next opportunity\n\
     /pause       leave the session open; resume it later from its journal\n\
     /quit        leave; the record stays on disk\n\
     \n\
     Anything else is a message to the agent, added to the conversation.\n"
}

fn exit_for(outcome: Outcome, engine: &Engine) -> Exit {
    match outcome {
        Outcome::Completed => {
            let severe = engine.investigation().findings.iter().any(|finding| {
                matches!(
                    finding.severity,
                    aporia_agent::Severity::Critical | aporia_agent::Severity::High
                )
            });
            // A change that fails what was run after it is not a clean ending, whatever was recorded.
            let failing = matches!(
                engine.investigation().change_check(),
                aporia_agent::check::ChangeCheck::Failing(_)
            );
            if severe || failing {
                Exit::Suspicious
            } else {
                Exit::Clean
            }
        }
        Outcome::NoPlan | Outcome::Cancelled => Exit::Clean,
        Outcome::Refused => Exit::Refused,
        Outcome::Failed => Exit::Provider,
        Outcome::BudgetExhausted => Exit::Budget,
    }
}
