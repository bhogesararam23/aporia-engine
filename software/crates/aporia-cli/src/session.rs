//! The session: the loop that drives the engine, and what a person can say to it.

use crate::approval::render_approval;
use crate::records::{name_of, resume_command};
use crate::refuse::did_you_mean;
use crate::run::Exit;
use crate::terminal::line;
use aporia_agent::engine::{Controller, Engine, EngineEvent, Outcome, Step};
use aporia_agent::scope::{ApprovalRequest, Decision};
use aporia_bench::outln;
use std::io::{IsTerminal, Write};
use std::sync::mpsc::{Receiver, TryRecvError};

/// How much of what the model says beside its tool calls is shown as it happens.
const SAID_CHARS: usize = 300;

/// The controller of every session here: it shows what happens and leaves each approval to the loop, which
/// either asks the person or, in a batch, renders the request and grants it. The ceilings bind either way.
pub struct Screen;

impl Controller for Screen {
    fn decide(&mut self, _request: &ApprovalRequest) -> Option<Decision> {
        None
    }

    fn event(&mut self, event: &EngineEvent) {
        render_event(event);
    }
}

/// The person at the other end of standard input. A thread reads it, so that a line can arrive while the
/// model is being waited for.
pub struct Person {
    lines: Receiver<std::io::Result<String>>,
    /// Whether standard input is a terminal. A pipe answers in order, one line per question.
    terminal: bool,
    /// Whether to wait for a line after every turn.
    every_turn: bool,
}

/// What a line the person typed did.
enum Said {
    /// Nothing the investigation needs to act on.
    Nothing,
    /// Something it should go on from.
    GoOn,
    /// The session is over.
    Leave(Exit),
}

impl Person {
    /// Start listening. `step` asks to stop after every turn even at a terminal.
    pub fn at_stdin(step: bool) -> Self {
        let (send, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::stdin().lines() {
                let failed = line.is_err();
                if send.send(line).is_err() || failed {
                    return;
                }
            }
        });
        let terminal = std::io::stdin().is_terminal();
        Self {
            lines,
            terminal,
            every_turn: step || !terminal,
        }
    }

    /// Between two turns: wait for a line, or take what was typed meanwhile and go on.
    fn between_turns(
        &self,
        engine: &mut Engine,
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> Option<Exit> {
        if !self.every_turn {
            return self.catch_up(engine, out, err);
        }
        loop {
            let _ = write!(out, "\n> ");
            let _ = out.flush();
            let Ok(line) = self.lines.recv() else {
                return Some(left_open(engine, out));
            };
            match heard(engine, line, out, err) {
                Said::Nothing => {}
                Said::GoOn => return None,
                Said::Leave(exit) => return Some(exit),
            }
        }
    }

    /// Act on everything typed so far, without waiting for more.
    fn catch_up(
        &self,
        engine: &mut Engine,
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> Option<Exit> {
        loop {
            match self.lines.try_recv() {
                Ok(line) => {
                    if let Said::Leave(exit) = heard(engine, line, out, err) {
                        return Some(exit);
                    }
                }
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => return Some(left_open(engine, out)),
            }
        }
    }

    /// Put an approval to the person. At a terminal, what was typed before the question was on the screen
    /// is a message and never the answer, a slip is asked about again, and anything longer than a yes or a
    /// no sends a plan back with those words. From a pipe, only a yes approves.
    fn approval(
        &self,
        engine: &mut Engine,
        request: &ApprovalRequest,
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> Option<Exit> {
        if self.terminal
            && let Some(exit) = self.catch_up(engine, out, err)
        {
            return Some(exit);
        }
        render_approval(out, &request.title, &request.detail);
        let revisable = self.terminal && engine.can_send_back();
        loop {
            let _ = write!(
                out,
                "{}",
                if revisable {
                    "approve? [y/n, or say what to change] "
                } else {
                    "approve? [y/N] "
                }
            );
            let _ = out.flush();
            let line = match self.lines.recv() {
                Ok(Ok(line)) => line,
                Ok(Err(error)) => {
                    let _ = writeln!(err, "aporia agent: cannot read the answer: {error}");
                    return decided(engine, Decision::Refuse, err);
                }
                // A closed terminal is not a refusal: the question is still there on resume.
                Err(_) if self.terminal => return Some(left_open(engine, out)),
                Err(_) => return decided(engine, Decision::Refuse, err),
            };
            let text = line.trim();
            match text.to_ascii_lowercase().as_str() {
                "y" | "yes" => return decided(engine, Decision::Approve, err),
                "n" | "no" => return decided(engine, Decision::Refuse, err),
                _ if !self.terminal => return decided(engine, Decision::Refuse, err),
                "" => {}
                _ if text.starts_with('/') => {
                    if let Said::Leave(exit) = heard(engine, Ok(line), out, err) {
                        return Some(exit);
                    }
                    if engine.cancelled() {
                        return None;
                    }
                }
                // One word is more likely an answer that was not understood than a change to a plan.
                _ if revisable && text.contains(char::is_whitespace) => {
                    return match engine.send_back(text) {
                        Ok(_) => None,
                        Err(error) => {
                            let _ = writeln!(err, "aporia agent: {error}");
                            Some(Exit::Record)
                        }
                    };
                }
                _ => {
                    let _ = writeln!(
                        out,
                        "please answer y or n{}",
                        if revisable {
                            ", or say in a few words what to change"
                        } else {
                            ""
                        }
                    );
                }
            }
        }
    }
}

/// Record a decision. `Some` only when the record could not be written.
fn decided(engine: &mut Engine, decision: Decision, err: &mut dyn Write) -> Option<Exit> {
    match engine.decide(decision) {
        Ok(()) => None,
        Err(error) => {
            let _ = writeln!(err, "aporia agent: {error}");
            Some(Exit::Record)
        }
    }
}

/// The input ended or the person left: the investigation stays open, and this says how to come back.
fn left_open(engine: &Engine, out: &mut dyn Write) -> Exit {
    let _ = writeln!(
        out,
        "\nleft open; continue with: {}",
        resume_command(engine.record_root())
    );
    Exit::Clean
}

/// Drive the engine to its end, or until the person leaves. `person` is absent in a batch, where every
/// approval inside the ceilings is granted.
pub fn run_session(
    engine: &mut Engine,
    person: Option<&Person>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    loop {
        let left = match engine.step() {
            Ok(Step::Turn) => person.and_then(|person| person.between_turns(engine, out, err)),
            Ok(Step::Approval(request)) => {
                if let Some(person) = person {
                    person.approval(engine, &request, out, err)
                } else {
                    render_approval(out, &request.title, &request.detail);
                    decided(engine, Decision::Approve, err)
                }
            }
            Ok(Step::Finished(outcome)) => {
                render_end(engine, outcome, out, err);
                return exit_for(outcome, engine);
            }
            Err(error) => {
                let _ = writeln!(err, "aporia agent: {error}");
                return Exit::Record;
            }
        };
        if let Some(exit) = left {
            return exit;
        }
    }
}

/// The end of an investigation: how it ended, what it found, where the record is and what to do with it.
fn render_end(engine: &Engine, outcome: Outcome, out: &mut dyn Write, err: &mut dyn Write) {
    let _ = writeln!(out, "\ninvestigation {}", outcome.as_str());
    let investigation = engine.investigation();
    for finding in &investigation.findings {
        let _ = writeln!(
            out,
            "  [{} / {}] {}",
            finding.kind.as_str(),
            finding.severity.as_str(),
            line(&finding.text)
        );
    }
    render_check(out, engine);
    if let (Outcome::Failed, Some(reason)) = (outcome, engine.failure()) {
        render_failure(err, engine, reason);
    }
    let name = name_of(engine.record_root());
    let _ = writeln!(out, "record: {}", engine.record_root().display());
    let _ = writeln!(out, "  aporia agent report {name}");
    if !investigation.changes.is_empty() {
        let _ = writeln!(out, "  aporia agent diff {name}");
        // An export never writes into the project, which is where most people are standing.
        let inside = match (std::env::current_dir(), engine.source().canonicalize()) {
            (Ok(here), Ok(source)) => here
                .canonicalize()
                .is_ok_and(|here| here.starts_with(source)),
            _ => false,
        };
        let up = if inside { "../" } else { "" };
        let _ = writeln!(out, "  aporia agent export {name} --out {up}changes.patch");
    }
}

/// The changes the investigation made in the workspace, as the person reads them.
#[must_use]
pub fn render_changes(
    investigation: &aporia_agent::investigation::Investigation,
    verdict: &str,
) -> String {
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
    let _ = writeln!(out, "checked by the host: {verdict}");
    out.push_str(&investigation.change_check().altered());
    out.push_str(&tried(investigation));
    out.push_str(&unread(investigation));
    out
}

/// Why the investigation stopped, and how to go on when there is anything left to go on with.
fn render_failure(err: &mut dyn Write, engine: &Engine, reason: &str) {
    let _ = writeln!(err, "aporia agent: {reason}");
    if engine.can_go_on() {
        let _ = writeln!(
            err,
            "nothing is lost; continue with: {}",
            resume_command(engine.record_root())
        );
    } else {
        let _ = writeln!(
            err,
            "the turn or tool-call budget is used up, so it cannot be continued"
        );
    }
}

/// What the host can say about the changes, printed as the investigation ends and before anyone reads the
/// model's own summary of them.
fn render_check(out: &mut dyn Write, engine: &Engine) {
    if !engine.investigation().changes.is_empty() {
        let _ = writeln!(out, "changes, checked by the host: {}", engine.verdict());
        let _ = write!(out, "{}", engine.investigation().change_check().altered());
        let _ = write!(out, "{}", tried(engine.investigation()));
        let _ = write!(out, "{}", unread(engine.investigation()));
    }
}

/// What the changed functions do with many inputs, under a heading.
fn tried(investigation: &aporia_agent::investigation::Investigation) -> String {
    match investigation.ledger.tried(&investigation.changes) {
        nothing if nothing.is_empty() => nothing,
        said => format!("what else the change alters:\n{said}"),
    }
}

/// Which changed files the model did not read to the end, under a heading.
fn unread(investigation: &aporia_agent::investigation::Investigation) -> String {
    match investigation.reading.changed_unread(&investigation.changes) {
        nothing if nothing.is_empty() => nothing,
        files => format!("changed without reading all of it:\n{files}"),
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
        EngineEvent::Turn { turn, .. } => outln!("turn {turn}"),
        EngineEvent::Shortened { limit } => outln!(
            "  the request did not fit the model's window; older tool output was left out ({} KiB kept) and it was sent again",
            limit / 1024
        ),
        EngineEvent::Writing { bytes, seconds } => {
            outln!("  the model is writing: {bytes} bytes after {seconds} s");
        }
        EngineEvent::Cut { reason } => outln!("  the reply was cut off: {}", line(reason)),
        EngineEvent::Said { text } => {
            // The whole reply is in the journal; here it is a glance at what the model is about.
            let text = line(text.trim());
            let shown: String = text.chars().take(SAID_CHARS).collect();
            let more = if shown.len() < text.len() { "…" } else { "" };
            outln!("  {shown}{more}");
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

/// Act on one line: a `/command`, or a message to the agent.
fn heard(
    engine: &mut Engine,
    line: std::io::Result<String>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Said {
    let line = match line {
        Ok(line) => line,
        Err(error) => {
            let _ = writeln!(err, "aporia agent: cannot read: {error}");
            return Said::Leave(Exit::Input);
        }
    };
    let text = line.trim();
    if text.is_empty() {
        return Said::Nothing;
    }
    if let Some(command) = text.strip_prefix('/') {
        return conversation_command(engine, command, out, err);
    }
    if let Err(error) = engine.say(text.to_string()) {
        let _ = writeln!(err, "aporia agent: {error}");
        return Said::Leave(Exit::Record);
    }
    Said::GoOn
}

/// One `/command`.
fn conversation_command(
    engine: &mut Engine,
    command: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Said {
    match command {
        "help" => {
            let _ = write!(out, "{}", commands_help());
        }
        "quit" | "exit" => return Said::Leave(left_open(engine, out)),
        "cancel" => {
            engine.cancel();
            let _ = writeln!(out, "the investigation stops here");
            return Said::GoOn;
        }
        "pause" => {
            if let Err(error) = engine.pause() {
                let _ = writeln!(err, "aporia agent: {error}");
                return Said::Leave(Exit::Record);
            }
            let _ = writeln!(
                out,
                "paused; continue with: {}",
                resume_command(engine.record_root())
            );
            return Said::Leave(Exit::Clean);
        }
        "approve" | "deny" | "save" => {
            let _ = writeln!(out, "`{command}` has nothing to do at this moment");
        }
        other => {
            if !show_state(engine, other, out) {
                let known = commands_help()
                    .split_whitespace()
                    .filter_map(|word| word.strip_prefix('/'));
                let _ = writeln!(
                    err,
                    "aporia agent: unknown command `/{other}`; try /help{}",
                    did_you_mean(other, known)
                );
            }
        }
    }
    Said::Nothing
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
            let _ = write!(
                out,
                "{}",
                render_changes(engine.investigation(), &engine.verdict())
            );
        }
        "diff" => {
            let _ = match aporia_agent::tools::export::changeset_from_record(engine.record_root()) {
                Ok(changes) if changes.set.is_empty() => {
                    writeln!(out, "no changes have been made to the workspace yet")
                }
                Ok(changes) => write!(out, "{}", changes.set.patch),
                Err(error) => writeln!(out, "the changes cannot be shown: {error}"),
            };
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
     /diff        those changes, line by line\n\
     /cancel      end the investigation and write its report\n\
     /pause       leave the session open; resume it later from its journal\n\
     /quit        leave without a word; the record stays open too\n\
     \n\
     Anything else is a message to the agent. It is read before the next turn, so a slow model\n\
     finishes its reply first.\n"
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
