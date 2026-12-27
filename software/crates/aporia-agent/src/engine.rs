//! The iterative investigation loop.
//!
//! One stateful loop: ask the model, validate every call it asked for, decide what is permitted,
//! run what is allowed, return every result with its call id, and repeat until the model
//! finishes, a budget runs out, the user cancels, or a decision is needed. The model never runs
//! a command by writing one: the registry validates and dispatches, and a call outside the
//! approved scope becomes a question for the person rather than a silent expansion.
//!
//! The engine is free of any terminal rendering. It reports progress as events and pauses when
//! it needs a decision, so the same loop serves the batch command, the interactive workbench and
//! the tests.

use crate::events::Event;
use crate::investigation::Investigation;
use crate::journal::{Journal, RecordError, format_utc, now_seconds};
use crate::provider::{Message, ModelProvider, ModelResponse, ToolCall, ToolSchema};
use crate::record::RecordDir;
use crate::scope::{ApprovalKind, ApprovalRequest, Decision, Risk, Scope, ScopeLimits};
use crate::session::{Phase, SessionStatus};
use crate::text::one_line;
use crate::tools::{
    ArtifactRef, Begin, InvocationTable, Registry, Session, ToolContext, ToolResult,
};
use aporia_sandbox::{CopyReport, Sandbox};
use aporia_store::Json;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// What a call that started before an interruption but never completed is told. It is never
/// run again: the previous process may have run it halfway.
pub(crate) const INTERRUPTED_TEXT: &str = "error[interrupted]: this call was started before an interruption and never completed; it was not run again";

/// Why an investigation could not be started or recorded.
#[derive(Debug)]
pub enum EngineError {
    Input(String),
    Sandbox(String),
    Record(RecordError),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Input(reason) => write!(f, "{reason}"),
            Self::Sandbox(reason) => write!(f, "the workspace could not be created: {reason}"),
            Self::Record(error) => {
                write!(f, "the investigation record could not be written: {error}")
            }
        }
    }
}

impl std::error::Error for EngineError {}

impl From<RecordError> for EngineError {
    fn from(value: RecordError) -> Self {
        Self::Record(value)
    }
}

/// How a person answers when no host asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Approve {
    /// The flag is the approval: everything inside the ceilings is allowed.
    Flag,
    /// Refuse everything.
    Never,
}

/// What the engine needs from its host.
pub trait Controller {
    /// Decide an approval request. `None` means the host will ask the person later, and the
    /// engine pauses.
    fn decide(&mut self, request: &ApprovalRequest) -> Option<Decision>;

    /// Progress and outcome events, for a renderer that wants them.
    fn event(&mut self, _event: &EngineEvent) {}
}

/// Something the engine reports while it works.
#[derive(Clone, Debug, PartialEq)]
pub enum EngineEvent {
    Started {
        objective: String,
        source: String,
    },
    Turn {
        turn: u64,
        tools: Vec<String>,
    },
    Tool {
        invocation: String,
        name: String,
        ok: bool,
        detail: String,
    },
    /// The request did not fit the model's window, so older tool output was left out of the conversation.
    Shortened {
        limit: u64,
    },
    /// The model is still writing its reply: this many bytes after this many seconds.
    Writing {
        bytes: u64,
        seconds: u64,
    },
    /// The reply was stopped, or the server stopped it, before the model ended it.
    Cut {
        reason: String,
    },
    /// What the model said beside its tool calls.
    Said {
        text: String,
    },
    ApprovalRequested {
        kind: String,
        title: String,
        detail: Json,
    },
    ApprovalDecided {
        kind: String,
        decision: String,
    },
    PlanProposed {
        version: u64,
    },
    Experiment {
        id: String,
        status: String,
    },
    Finished {
        outcome: String,
    },
}

/// Says now and then how far a reply has come, so that a slow model can be told from a dead one.
struct Progress {
    started: Instant,
    next: u64,
    bytes: u64,
    /// The start of what was written, for a reply that never ends.
    text: String,
}

impl Progress {
    /// The seconds between two notices; the first comes after as many.
    const EVERY: u64 = 30;
    /// The bytes of an unfinished reply that go into the record.
    const KEPT: usize = 32 * 1024;

    fn new() -> Self {
        Self {
            started: Instant::now(),
            next: Self::EVERY,
            bytes: 0,
            text: String::new(),
        }
    }

    fn wrote(&mut self, bytes: u64, new: &str) -> Option<EngineEvent> {
        self.bytes = bytes;
        if self.text.len() < Self::KEPT {
            self.text.push_str(new);
            let mut end = self.text.len().min(Self::KEPT);
            while !self.text.is_char_boundary(end) {
                end -= 1;
            }
            self.text.truncate(end);
        }
        let seconds = self.started.elapsed().as_secs();
        if seconds < self.next || bytes == 0 {
            return None;
        }
        self.next = seconds + Self::EVERY;
        Some(EngineEvent::Writing { bytes, seconds })
    }
}

/// The plan version an approval is about, when it is about one.
fn plan_version(request: &ApprovalRequest) -> Option<u64> {
    let fields = crate::json::fields(&request.detail)?;
    crate::json::field(fields, "plan")?;
    crate::json::field(fields, "version").and_then(Json::as_u64)
}

/// Why the engine stopped asking the model.
#[derive(Clone, Debug, PartialEq)]
pub enum Wait {
    /// A decision is needed before anything else may happen.
    Approval(ApprovalRequest),
    /// The engine is finished; the outcome says how.
    Done(Outcome),
}

/// One step of the loop.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// A model turn happened; more may follow.
    Turn,
    /// A decision is needed before anything else may happen.
    Approval(ApprovalRequest),
    /// The investigation ended.
    Finished(Outcome),
}

/// The end state of an investigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Completed,
    NoPlan,
    Refused,
    Failed,
    BudgetExhausted,
    Cancelled,
}

impl Outcome {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::NoPlan => "no_plan",
            Self::Refused => "refused",
            Self::Failed => "failed",
            Self::BudgetExhausted => "budget_exhausted",
            Self::Cancelled => "cancelled",
        }
    }

    #[must_use]
    pub fn is_success(self) -> bool {
        matches!(self, Self::Completed | Self::NoPlan)
    }
}

/// Everything one investigation needs.
pub struct EngineConfig {
    pub source: PathBuf,
    pub objective: String,
    pub provider: Box<dyn ModelProvider>,
    /// The ceiling: the programs a plan may ask for.
    pub allow_exec: Vec<String>,
    /// The ceiling: whether a plan may ask to edit the workspace.
    pub allow_write: bool,
    pub max_turns: usize,
    pub max_tool_calls: usize,
    pub total_timeout_ms: u64,
    pub workdir: PathBuf,
    pub instrument: PathBuf,
    /// Run programs with an empty `HOME` inside the investigation record instead of the user's.
    /// Recorded in `session.started`, so a resume keeps it.
    pub private_home: bool,
    /// What the programs this session starts may see and reach. Recorded in `session.started`.
    pub isolation: crate::isolation::IsolationConfig,
    /// How many bytes of conversation are kept before the oldest tool outputs are elided
    /// ([`crate::context::CONTEXT_LIMIT`] by default). A local model with a small window needs a smaller
    /// one: at four bytes to a token the default is about 64 000 tokens. Recorded in `session.started`
    /// when it is not the default, so a resume prunes exactly as the session did.
    pub context_limit: usize,
    /// Files of the project, by name, that are copied although they hold credentials. No tool shows them.
    pub include_files: Vec<String>,
}

impl std::fmt::Debug for EngineConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EngineConfig")
            .field("source", &self.source)
            .field("objective", &self.objective)
            .field("provider", &self.provider.describe())
            .field("allow_exec", &self.allow_exec)
            .field("allow_write", &self.allow_write)
            .field("max_turns", &self.max_turns)
            .field("max_tool_calls", &self.max_tool_calls)
            .field("total_timeout_ms", &self.total_timeout_ms)
            .field("workdir", &self.workdir)
            .field("instrument", &self.instrument)
            .field("private_home", &self.private_home)
            .field("isolation", &self.isolation)
            .field("context_limit", &self.context_limit)
            .field("include_files", &self.include_files)
            .finish()
    }
}

/// The controller that approves everything the ceilings allow.
#[derive(Debug)]
pub struct AutoApprove;

impl Controller for AutoApprove {
    fn decide(&mut self, _request: &ApprovalRequest) -> Option<Decision> {
        Some(Decision::Approve)
    }
}

/// The controller that refuses everything.
#[derive(Debug)]
pub struct DenyAll;

impl Controller for DenyAll {
    fn decide(&mut self, _request: &ApprovalRequest) -> Option<Decision> {
        Some(Decision::Refuse)
    }
}

/// The controller that answers from a prepared list, for tests.
#[derive(Debug)]
pub struct ScriptedDecisions {
    answers: std::collections::VecDeque<Decision>,
}

impl ScriptedDecisions {
    #[must_use]
    pub fn new(answers: Vec<Decision>) -> Self {
        Self {
            answers: answers.into(),
        }
    }
}

impl Controller for ScriptedDecisions {
    fn decide(&mut self, _request: &ApprovalRequest) -> Option<Decision> {
        self.answers.pop_front()
    }
}

/// The engine.
pub struct Engine {
    pub(crate) config: EngineConfig,
    pub(crate) record: RecordDir,
    pub(crate) sandbox: Sandbox,
    pub(crate) copy: CopyReport,
    pub(crate) registry: Registry,
    pub(crate) controller: Box<dyn Controller>,
    pub(crate) messages: Vec<Message>,
    pub(crate) invocations: InvocationTable,
    pub(crate) investigation: Investigation,
    pub(crate) scope: Option<Scope>,
    pub(crate) approvals: Vec<(ApprovalKind, Decision)>,
    pub(crate) artifacts: Vec<ArtifactRef>,
    pub(crate) pending: Option<ApprovalRequest>,
    /// Calls a previous process requested but never started; a resume runs them once.
    pub(crate) resume_calls: Vec<ToolCall>,
    /// How many times each exact (name, arguments) call has failed. A third identical attempt
    /// is refused: the model must change its approach, not burn the budget repeating itself.
    pub(crate) failed_signatures: std::collections::BTreeMap<String, u32>,
    /// How many messages this process began with. Replies from before a resume came from a server that may
    /// have been restarted since, so they are not held against this one.
    pub(crate) opened_with: usize,
    /// What the host said about the project when the session began (`opening_notes`).
    pub(crate) notes: Vec<String>,
    /// What is installed for the project, as this machine has it now.
    pub(crate) dependencies: crate::dependencies::Dependencies,
    /// The tools the last request offered, so that a call to one that was left out (withheld for a
    /// stall, or while a plan is overdue) is refused and not run. `None` before the first request.
    pub(crate) offered: Option<Vec<String>>,
    pub(crate) turns: usize,
    pub(crate) calls: usize,
    pub(crate) phase: Phase,
    pub(crate) status: SessionStatus,
    pub(crate) failure: Option<String>,
    /// Why the last reply was cut off, until the model has been told.
    pub(crate) cut: Option<String>,
    /// How many bytes of a reply had come when the time for it was over.
    pub(crate) written: u64,
    pub(crate) deadline: Instant,
    pub(crate) cancel: Arc<AtomicBool>,
    pub(crate) started: String,
    pub(crate) provider_name: String,
}

// The engine's own state is in the investigation record; the debug form is for a person reading a
// log line, so it names what matters and leaves the rest out.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Engine")
            .field("objective", &self.investigation.objective)
            .field("status", &self.status.as_str())
            .field("phase", &self.phase.as_str())
            .field("turns", &self.turns)
            .field("calls", &self.calls)
            .field("scope", &self.scope)
            .field("pending", &self.pending.is_some())
            .field("findings", &self.investigation.findings.len())
            .field("experiments", &self.investigation.experiments.len())
            .finish()
    }
}

impl Engine {
    /// Start an investigation: inspect, copy the project, open the record, say hello to the model.
    pub fn start(
        config: EngineConfig,
        controller: Box<dyn Controller>,
        registry: Registry,
    ) -> Result<Self, EngineError> {
        if config.objective.trim().is_empty() {
            return Err(EngineError::Input("the objective is empty".to_string()));
        }
        let inspection = crate::inspect::inspect(&config.source)
            .map_err(|error| EngineError::Input(error.to_string()))?;
        let started = format_utc(now_seconds());
        let provider_name = config.provider.describe();
        let mut record = RecordDir::create(&config.workdir).map_err(EngineError::Record)?;
        let (sandbox, copy) =
            Sandbox::create_including(&config.source, record.workspace(), &config.include_files)
                .map_err(|error| EngineError::Sandbox(error.to_string()))?;
        record
            .write_json("sandbox.json", &copy_json(&copy))
            .map_err(EngineError::Record)?;
        record
            .write_json("inspection.json", &inspection.to_json())
            .map_err(EngineError::Record)?;

        let mut investigation = Investigation {
            objective: config.objective.clone(),
            ..Investigation::default()
        };
        for fact in &inspection.facts {
            investigation.add_evidence(
                "fact",
                format!("{} {}: {}", fact.id, fact.path, fact.detail),
            );
        }

        let dependencies = installed(&config, &copy);
        let notes = opening_notes(&copy, &config.include_files, &dependencies);
        let messages = opening_messages(&config, &inspection, &notes);

        let mut started_fields = vec![
            ("objective", Json::text(&config.objective)),
            ("source", Json::text(config.source.display().to_string())),
            ("provider", Json::text(&provider_name)),
            (
                "allow_exec",
                Json::Arr(config.allow_exec.iter().map(Json::text).collect()),
            ),
            ("allow_write", Json::Bool(config.allow_write)),
            ("private_home", Json::Bool(config.private_home)),
            ("isolation", config.isolation.to_json()),
            ("max_turns", Json::count(config.max_turns as u64)),
            ("max_tool_calls", Json::count(config.max_tool_calls as u64)),
            ("timeout_ms", Json::count(config.total_timeout_ms)),
            ("facts", Json::count(inspection.facts.len() as u64)),
            ("started", Json::text(&started)),
        ];
        // Written only when it is not the default, so a session that does not set it records the bytes it
        // always did.
        if config.context_limit != crate::context::CONTEXT_LIMIT {
            started_fields.push(("context_limit", Json::count(config.context_limit as u64)));
        }
        if !notes.is_empty() {
            started_fields.push(("notes", Json::Arr(notes.iter().map(Json::text).collect())));
        }
        record
            .journal_mut()
            .append("session.started", Json::object(started_fields))
            .map_err(EngineError::Record)?;

        let deadline = Instant::now() + Duration::from_millis(config.total_timeout_ms.max(1));
        let engine = Self {
            config,
            record,
            sandbox,
            copy,
            registry,
            controller,
            messages,
            invocations: InvocationTable::new(),
            investigation,
            scope: None,
            approvals: Vec::new(),
            artifacts: Vec::new(),
            pending: None,
            resume_calls: Vec::new(),
            failed_signatures: std::collections::BTreeMap::new(),
            opened_with: 0,
            notes,
            dependencies,
            offered: None,
            turns: 0,
            calls: 0,
            phase: Phase::Inspecting,
            status: SessionStatus::Active,
            failure: None,
            cut: None,
            written: 0,
            deadline,
            cancel: Arc::new(AtomicBool::new(false)),
            started,
            provider_name,
        };
        engine.checkpoint()?;
        Ok(engine)
    }

    /// What the host told the model about the project before anything began, for the person to read too.
    #[must_use]
    pub fn opening_notes(&self) -> &[String] {
        &self.notes
    }

    /// A message from the user, journalled and added to the conversation at once. The model
    /// reads it on its next turn; a crash before then loses nothing, because the words are
    /// already in the record.
    pub fn say(&mut self, text: impl Into<String>) -> Result<(), EngineError> {
        let text = text.into();
        self.journal(
            "user.message",
            Json::object(vec![("text", Json::text(&text))]),
        )?;
        self.messages.push(Message::user(text));
        Ok(())
    }

    /// Ask the investigation to stop at the next opportunity.
    pub fn cancel(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    /// Whether a stop was asked for.
    #[must_use]
    pub fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }

    /// Whether the investigation is still open.
    #[must_use]
    pub fn status(&self) -> SessionStatus {
        self.status
    }

    /// The current phase.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Why the session failed, once it has: the provider's own error, a refusal, a record fault.
    #[must_use]
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// The state of the investigation, for a renderer.
    #[must_use]
    pub fn investigation(&self) -> &Investigation {
        &self.investigation
    }

    /// The conversation as the provider sees it. A host can render it; a test can check that
    /// every assistant tool call has its tool result.
    #[must_use]
    pub fn transcript(&self) -> Vec<Message> {
        crate::context::fitted(&self.messages, self.config.context_limit)
    }

    /// The approved scope, if any.
    #[must_use]
    pub fn scope(&self) -> Option<&Scope> {
        self.scope.as_ref()
    }

    /// The tools this session currently offers the model.
    #[must_use]
    pub fn tool_names(&self) -> Vec<String> {
        self.allowed_tools()
            .into_iter()
            .map(|tool| tool.name)
            .collect()
    }

    /// Run until the engine needs a decision, needs input, or ends.
    pub fn resume(&mut self) -> Result<Wait, EngineError> {
        loop {
            match self.step()? {
                Step::Turn => {}
                Step::Approval(request) => return Ok(Wait::Approval(request)),
                Step::Finished(outcome) => return Ok(Wait::Done(outcome)),
            }
        }
    }

    /// One step of the loop: a model turn, a decision to make, or the end.
    ///
    /// The interactive workbench drives this step by step, so the person can speak between turns
    /// and answer approvals as they arrive; a batch run simply loops over it. Every step leaves a
    /// checkpoint behind it, so a process that dies between steps leaves a readable summary.
    pub fn step(&mut self) -> Result<Step, EngineError> {
        let outcome = self.step_inner();
        self.checkpoint()?;
        outcome
    }

    /// Pause the session: the record stays open and a resume continues from it.
    pub fn pause(&mut self) -> Result<(), EngineError> {
        if !self.status.is_open() {
            return Ok(());
        }
        self.journal("session.paused", Json::object(Vec::new()))?;
        self.status = SessionStatus::Paused;
        self.checkpoint()
    }

    /// Whether programs run with a private, empty `HOME`; a resumed session reports what the
    /// record said.
    #[must_use]
    pub fn private_home(&self) -> bool {
        self.config.private_home
    }

    /// What the host says about the workspace's changes.
    #[must_use]
    pub fn verdict(&self) -> String {
        self.investigation.verdict(self.sandbox.root())
    }

    /// The project under investigation, as it was named.
    #[must_use]
    pub fn source(&self) -> &std::path::Path {
        &self.config.source
    }

    /// The directory this investigation's record lives in.
    #[must_use]
    pub fn record_root(&self) -> &std::path::Path {
        self.record.root()
    }

    /// Write the derived checkpoint. The journal stays authoritative; this file exists so
    /// `list` and `status` do not replay every event, and a stale or corrupt one is rebuilt
    /// from the journal on resume rather than trusted.
    pub(crate) fn checkpoint(&self) -> Result<(), EngineError> {
        let id = self.record.root().file_name().map_or_else(
            || "investigation".to_string(),
            |name| name.to_string_lossy().to_string(),
        );
        let state = crate::session::SessionState {
            schema: crate::session::SESSION_SCHEMA,
            id,
            phase: self.phase,
            status: self.status,
            objective: self.investigation.objective.clone(),
            source: self.config.source.display().to_string(),
            provider: self.provider_name.clone(),
            started: self.started.clone(),
            updated: format_utc(now_seconds()),
            turns: self.turns as u64,
            calls: self.calls as u64,
            plan_version: self.investigation.revisions.len() as u64,
            approved_version: self.investigation.approved_version.unwrap_or(0),
        };
        self.record
            .write_checkpoint(&state)
            .map_err(EngineError::Record)
    }

    fn step_inner(&mut self) -> Result<Step, EngineError> {
        if self.cancel.load(Ordering::SeqCst) {
            return Ok(Step::Finished(self.finish(SessionStatus::Cancelled, None)));
        }
        if !self.budget_available() {
            // A refusal or a failure already decided the outcome; the budget check only
            // decides the outcome when nothing else has.
            let status = match self.status {
                SessionStatus::Active => SessionStatus::BudgetExhausted,
                other => other,
            };
            let reason = self
                .failure
                .clone()
                .or_else(|| Some("a budget ran out before the investigation finished".to_string()));
            return Ok(Step::Finished(self.finish(status, reason)));
        }
        if let Some(request) = self.pending.clone() {
            match self.controller.decide(&request) {
                Some(decision) => {
                    self.decide(decision)?;
                    if self.status != SessionStatus::Active {
                        // A refusal ends the investigation; nothing else runs.
                        let status = self.status;
                        let reason = self.failure.clone();
                        return Ok(Step::Finished(self.finish(status, reason)));
                    }
                }
                None => return Ok(Step::Approval(request)),
            }
        }
        // Calls a previous process requested but never started run here, once, before the model
        // is asked again. A call that was started but never completed is not in this queue: the
        // ledger reports it as interrupted instead.
        if !self.resume_calls.is_empty() {
            let calls = std::mem::take(&mut self.resume_calls);
            for call in calls {
                match self.run_call(&call)? {
                    CallOutcome::Continue => {}
                    CallOutcome::Stop => {
                        return Ok(Step::Finished(self.finish(SessionStatus::Completed, None)));
                    }
                    CallOutcome::NeedsApproval => {
                        return Ok(Step::Approval(
                            self.pending.clone().expect("a pending approval"),
                        ));
                    }
                }
            }
            return Ok(Step::Turn);
        }
        let Some(response) = self.ask()? else {
            // `ask` recorded why; keep that reason instead of replacing it with a generic one.
            let reason = self
                .failure
                .clone()
                .unwrap_or_else(|| "the provider did not answer".to_string());
            return Ok(Step::Finished(
                self.finish(SessionStatus::Failed, Some(reason)),
            ));
        };
        let calls = response.tool_calls;
        self.messages.push(Message::assistant(
            crate::context::kept_text(response.content, response.cut.is_some()),
            calls.clone(),
        ));
        self.cut = response.cut;
        if calls.is_empty() {
            if let Some(reason) = crate::context::silence(&self.messages[self.opened_with..]) {
                return Ok(Step::Finished(
                    self.finish(SessionStatus::Failed, Some(reason)),
                ));
            }
            self.messages.push(Message::user(
                "Your message contained no tool call. Use the tools you were given, or finish.",
            ));
            return Ok(Step::Turn);
        }
        for call in calls {
            match self.run_call(&call)? {
                CallOutcome::Continue => {}
                CallOutcome::Stop => {
                    return Ok(Step::Finished(self.finish(SessionStatus::Completed, None)));
                }
                CallOutcome::NeedsApproval => {
                    return Ok(Step::Approval(
                        self.pending.clone().expect("a pending approval"),
                    ));
                }
            }
        }
        Ok(Step::Turn)
    }

    /// Answer the pending approval and continue.
    pub fn decide(&mut self, decision: Decision) -> Result<(), EngineError> {
        let Some(request) = self.pending.take() else {
            return Ok(());
        };
        self.journal(
            "approval.decided",
            Json::object(vec![
                ("kind", Json::text(request.kind.as_str())),
                ("decision", Json::text(decision.as_str())),
            ]),
        )?;
        self.controller.event(&EngineEvent::ApprovalDecided {
            kind: request.kind.as_str().to_string(),
            decision: decision.as_str().to_string(),
        });
        self.approvals.push((request.kind, decision));
        let program = crate::json::fields(&request.detail)
            .and_then(|fields| crate::json::field(fields, "program"))
            .and_then(Json::as_str)
            .map(str::to_string);
        match request.kind {
            ApprovalKind::Plan => {
                if decision == Decision::Approve {
                    self.apply_approval(&request)?;
                } else {
                    self.status = SessionStatus::Refused;
                    self.failure = Some("the plan was refused".to_string());
                }
            }
            ApprovalKind::ScopeExpansion => {
                if decision == Decision::Approve {
                    self.apply_approval(&request)?;
                } else if let Some(program) = program {
                    // Refusing one program is not refusing the investigation: the agent
                    // continues inside the scope that is still approved.
                    self.host_note(format!(
                        "The request to run `{program}` was refused. Continue within the approved scope."
                    ))?;
                } else {
                    // A refused revision: record the refusal against the version it named and
                    // keep working under the previously approved scope.
                    let named = crate::json::fields(&request.detail)
                        .and_then(|fields| crate::json::field(fields, "version"))
                        .and_then(Json::as_u64);
                    if let Some(version) = named
                        && let Some(revision) = self
                            .investigation
                            .revisions
                            .iter_mut()
                            .find(|revision| revision.version == version)
                    {
                        revision.decision = Some(Decision::Refuse);
                    }
                    self.journal(
                        "plan.decided",
                        Json::object(vec![
                            ("version", named.map_or(Json::Null, Json::count)),
                            ("decision", Json::text("refuse")),
                        ]),
                    )?;
                    self.host_note(
                        "The plan revision was refused. Continue under the approved plan."
                            .to_string(),
                    )?;
                }
            }
            ApprovalKind::ChangesetExport => {
                self.decide_export(&request, decision)?;
            }
        }
        Ok(())
    }

    /// Whether the pending approval is a plan, which a person may send back with what should change.
    #[must_use]
    pub fn can_send_back(&self) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|request| plan_version(request).is_some())
    }

    /// Send the pending plan back: this version is not approved and the investigation goes on, with
    /// `text` as what the person wants changed. Returns whether there was a plan to send back.
    ///
    /// # Errors
    /// The record could not be written.
    pub fn send_back(&mut self, text: &str) -> Result<bool, EngineError> {
        let Some(version) = self.pending.as_ref().and_then(plan_version) else {
            return Ok(false);
        };
        let kind = self
            .pending
            .take()
            .map_or(ApprovalKind::Plan, |request| request.kind);
        self.journal(
            "approval.returned",
            Json::object(vec![
                ("kind", Json::text(kind.as_str())),
                ("version", Json::count(version)),
            ]),
        )?;
        self.journal(
            "plan.decided",
            Json::object(vec![
                ("version", Json::count(version)),
                ("decision", Json::text("refuse")),
            ]),
        )?;
        if let Some(revision) = self
            .investigation
            .revisions
            .iter_mut()
            .find(|revision| revision.version == version)
        {
            revision.decision = Some(Decision::Refuse);
        }
        self.say(format!(
            "Plan version {version} is not approved yet. Propose a revised plan. What should change: {text}"
        ))?;
        self.checkpoint()?;
        Ok(true)
    }

    /// An export decision: the write to the user's destination happens here, only after the
    /// approval is journalled, and the outcome is told to the model either way.
    fn decide_export(
        &mut self,
        request: &ApprovalRequest,
        decision: Decision,
    ) -> Result<(), EngineError> {
        let fields = crate::json::fields(&request.detail);
        let destination = fields
            .and_then(|fields| crate::json::string(fields, "destination").ok())
            .unwrap_or_default()
            .to_string();
        let files = fields
            .and_then(|fields| crate::json::u64_value(fields, "files").ok())
            .unwrap_or(0);
        if destination.is_empty() {
            return Ok(());
        }
        if decision == Decision::Refuse {
            self.host_note(format!(
                "The export to {destination} was refused. The patch stays in the record as {}.",
                crate::tools::export::PATCH_ARTEFACT
            ))?;
            return Ok(());
        }
        let patch = self
            .record
            .root()
            .join(crate::tools::export::PATCH_ARTEFACT);
        let bytes = match std::fs::read(&patch) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.host_note(format!(
                    "The export to {destination} could not read the prepared patch: {error}"
                ))?;
                return Ok(());
            }
        };
        // An export from the model's request creates a new file and never replaces one (the tool
        // refused an existing destination before asking; this refuses one that appeared since).
        match crate::tools::export::write_export(std::path::Path::new(&destination), &bytes, false)
        {
            Ok(()) => {
                self.journal(
                    "changeset.exported",
                    Json::object(vec![
                        ("destination", Json::text(&destination)),
                        ("files", Json::count(files)),
                        ("by", Json::text("approval")),
                    ]),
                )?;
                self.host_note(format!(
                    "The changeset was exported to {destination} ({files} file(s))."
                ))?;
            }
            Err(error) => {
                self.host_note(format!(
                    "The export to {destination} failed: {error}. The patch stays in the record."
                ))?;
            }
        }
        Ok(())
    }

    /// A statement from the host into the conversation, journalled so a resume reconstructs it.
    fn host_note(&mut self, text: String) -> Result<(), EngineError> {
        self.journal("host.note", Json::object(vec![("text", Json::text(&text))]))?;
        self.messages.push(Message::user(text));
        Ok(())
    }

    /// Copy the installed directories that belong inside the workspace, once a plan may run programs and
    /// they are not there yet.
    pub(crate) fn bring_dependencies(&mut self) -> Result<(), EngineError> {
        if self
            .scope
            .as_ref()
            .is_none_or(|scope| scope.allow_exec.is_empty())
        {
            return Ok(());
        }
        for path in self.dependencies.to_copy().to_vec() {
            if self.sandbox.has_installed(&path) {
                continue;
            }
            match self.sandbox.copy_installed(&self.config.source, &path) {
                Ok(tree) => self.journal(
                    "dependencies.copied",
                    Json::object(vec![
                        ("path", Json::text(&path)),
                        ("files", Json::count(tree.files as u64)),
                        ("bytes", Json::count(tree.bytes)),
                    ]),
                )?,
                Err(error) => {
                    self.host_note(format!("`{path}` could not be copied: {error}"))?;
                }
            }
        }
        Ok(())
    }

    /// The pending approval, if the engine is waiting for one.
    #[must_use]
    pub fn pending_approval(&self) -> Option<&ApprovalRequest> {
        self.pending.as_ref()
    }

    /// Write the final report and close the record.
    pub fn finish(&mut self, status: SessionStatus, failure: Option<String>) -> Outcome {
        let outcome = match status {
            SessionStatus::Completed => Outcome::Completed,
            SessionStatus::NoPlan => Outcome::NoPlan,
            SessionStatus::Refused => Outcome::Refused,
            SessionStatus::Cancelled => Outcome::Cancelled,
            SessionStatus::BudgetExhausted => Outcome::BudgetExhausted,
            SessionStatus::Failed | SessionStatus::Paused | SessionStatus::Active => {
                Outcome::Failed
            }
        };
        self.status = status;
        self.phase = Phase::Finished;
        if failure.is_some() {
            self.failure = failure;
        }
        let finished = format_utc(now_seconds());
        let event = Event::SessionFinished {
            status: status.as_str().to_string(),
            failure: self.failure.clone(),
            turns: self.turns as u64,
            calls: self.calls as u64,
        };
        let _ = self.journal(event.kind(), event.payload());
        // Hundreds of megabytes of somebody else's code are no part of the record; a resume copies them again.
        for path in self.dependencies.to_copy() {
            self.sandbox.remove_installed(path);
        }
        crate::before::tidy(
            self.record.root(),
            self.sandbox.root(),
            self.dependencies.to_copy(),
            status == SessionStatus::Completed,
        );
        let summary = crate::report::render_v2_report(&self.summary());
        let _ = self.record.write_text("report.md", &summary);
        let _ = self
            .record
            .write_json("investigation.json", &self.summary_json());
        let manifest = self.manifest_json(&finished);
        let _ = self.record.finish(&manifest);
        self.controller.event(&EngineEvent::Finished {
            outcome: outcome.as_str().to_string(),
        });
        outcome
    }

    /// A machine-readable summary of the investigation.
    #[must_use]
    pub fn summary_json(&self) -> Json {
        Json::object(vec![
            ("schema", Json::count(2)),
            ("objective", Json::text(&self.investigation.objective)),
            ("status", Json::text(self.status.as_str())),
            ("phase", Json::text(self.phase.as_str())),
            ("provider", Json::text(&self.provider_name)),
            ("started", Json::text(&self.started)),
            ("finished", Json::text(format_utc(now_seconds()))),
            ("turns", Json::count(self.turns as u64)),
            ("calls", Json::count(self.calls as u64)),
            ("plan", self.investigation.to_json()),
            (
                "artifacts",
                Json::Arr(self.artifacts.iter().map(ArtifactRef::to_json).collect()),
            ),
            (
                "approvals",
                Json::Arr(
                    self.approvals
                        .iter()
                        .map(|(kind, decision)| {
                            Json::object(vec![
                                ("kind", Json::text(kind.as_str())),
                                ("decision", Json::text(decision.as_str())),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "failure",
                self.failure.as_ref().map_or(Json::Null, Json::text),
            ),
            (
                "journal",
                Json::object(vec![
                    ("events", Json::count(self.record.journal().events())),
                    ("head", Json::text(self.record.journal().head())),
                ]),
            ),
            ("workspace", Json::text("workspace")),
        ])
    }

    fn summary(&self) -> crate::report::V2Summary<'_> {
        let experiments = self.investigation.ranked_experiments();
        crate::report::V2Summary {
            objective: &self.investigation.objective,
            status: self.status.as_str(),
            provider: &self.provider_name,
            turns: self.turns,
            calls: self.calls,
            findings: &self.investigation.findings,
            experiments,
            changes: &self.investigation.changes,
            verdict: self.verdict(),
            altered: self.investigation.change_check().altered(),
            tried: self.investigation.ledger.tried(&self.investigation.changes),
            read: self
                .investigation
                .reading
                .describe(&self.investigation.changes),
            passages: &self.investigation.passages,
            failure: self.failure.as_deref(),
            notes: &self.notes,
            root: self.record.root(),
            delivery: self.investigation.delivery.as_ref(),
            artifacts: &self.artifacts,
            approvals: &self.approvals,
            journal_events: self.record.journal().events(),
            journal_head: self.record.journal().head(),
        }
    }

    fn manifest_json(&mut self, finished: &str) -> Json {
        Json::object(vec![
            ("schema", Json::count(2)),
            (
                "tool",
                Json::text(format!("aporia agent {}", env!("CARGO_PKG_VERSION"))),
            ),
            ("started", Json::text(&self.started)),
            ("finished", Json::text(finished)),
            ("outcome", Json::text(self.status.as_str())),
            ("objective", Json::text(&self.investigation.objective)),
            ("provider", Json::text(&self.provider_name)),
            (
                "budgets",
                Json::object(vec![
                    (
                        "allow_exec",
                        Json::Arr(self.config.allow_exec.iter().map(Json::text).collect()),
                    ),
                    ("allow_write", Json::Bool(self.config.allow_write)),
                    ("max_turns", Json::count(self.config.max_turns as u64)),
                    (
                        "max_tool_calls",
                        Json::count(self.config.max_tool_calls as u64),
                    ),
                    (
                        "total_timeout_ms",
                        Json::count(self.config.total_timeout_ms),
                    ),
                ]),
            ),
            (
                "counts",
                Json::object(vec![
                    ("workspace_files", Json::count(self.copy.files.len() as u64)),
                    ("turns", Json::count(self.turns as u64)),
                    ("tool_calls", Json::count(self.calls as u64)),
                    (
                        "findings",
                        Json::count(self.investigation.findings.len() as u64),
                    ),
                    (
                        "experiments",
                        Json::count(self.investigation.experiments.len() as u64),
                    ),
                    ("artifacts", Json::count(self.artifacts.len() as u64)),
                ]),
            ),
            (
                "journal",
                Json::object(vec![
                    ("events", Json::count(self.record.journal_mut().events())),
                    ("head", Json::text(self.record.journal_mut().head())),
                ]),
            ),
            (
                "failure",
                self.failure.as_ref().map_or(Json::Null, Json::text),
            ),
            ("workspace", Json::text("workspace")),
            // The derived files are written before the manifest, so their digests can be recorded
            // here: `report` then shows the text the investigation wrote, or says it cannot tell.
            (
                "derived",
                crate::record::derived_digests(self.record.root()),
            ),
        ])
    }

    /// The ceiling this session was configured with.
    fn limits(&self) -> ScopeLimits {
        ScopeLimits {
            allow_exec: self.config.allow_exec.clone(),
            allow_write: self.config.allow_write,
            allow_network: self.config.isolation.ask_network,
            max_turns: self.config.max_turns as u64,
            max_tool_calls: self.config.max_tool_calls as u64,
            timeout_ms: self.config.total_timeout_ms,
        }
    }

    /// The schemas the model may see on this turn.
    fn allowed_tools(&self) -> Vec<ToolSchema> {
        // A tool the model has called on every one of its last turns, notice or not, is not offered this
        // turn (see `context::withheld_tool`).
        let withheld = crate::context::withheld_tool(&self.messages);
        // A plan that is overdue leaves out every tool but the plan's own (see `context::planning_due`).
        let planning = self.planning_due();
        self.registry
            .schemas()
            .into_iter()
            .filter(|schema| self.tool_permitted(&schema.name))
            .filter(|schema| withheld.as_deref() != Some(schema.name.as_str()))
            .filter(|schema| {
                !planning || crate::context::PLAN_PHASE_TOOLS.contains(&schema.name.as_str())
            })
            .collect()
    }

    /// Turns of looking allowed before a plan is due: a third of the budget, and never fewer than six.
    fn planning_limit(&self) -> usize {
        (self.config.max_turns / 3).max(6)
    }

    fn planning_due(&self) -> bool {
        let limit = self.planning_limit();
        // Only before a plan has been approved: afterwards the tools are the plan's to use.
        self.scope.is_none()
            && crate::context::planning_due(
                &self.messages,
                limit,
                !self.investigation.revisions.is_empty(),
            )
    }

    fn tool_permitted(&self, name: &str) -> bool {
        match self.registry.get(name).map(|tool| tool.meta().risk) {
            Some(Risk::ReadOnly) => true,
            Some(Risk::WorkspaceWrite) => {
                self.scope.as_ref().is_some_and(|scope| scope.allow_write)
            }
            // Also when the plan named no program and the session allows one: calling it is how the model
            // asks, and a tool it is not offered is one it does not know to ask for (live run 28).
            Some(Risk::Execute) => self.scope.as_ref().is_some_and(|scope| {
                !scope.allow_exec.is_empty() || !self.config.allow_exec.is_empty()
            }),
            None => false,
        }
    }

    /// Send the conversation. When the server says that it does not fit the model's window, leave more of the
    /// older tool output out and ask again: nobody can know a model's bytes per token beforehand, and a
    /// session of an hour ended on it in live run 29. The new limit is journalled, so a resume keeps it.
    fn complete(
        &mut self,
        tools: Vec<ToolSchema>,
    ) -> Result<Result<ModelResponse, crate::provider::ProviderError>, EngineError> {
        let mut request = crate::provider::ModelRequest {
            messages: crate::context::fitted(&self.messages, self.config.context_limit),
            tools,
        };
        loop {
            let mut progress = Progress::new();
            let controller = &mut self.controller;
            let answer = self
                .config
                .provider
                .complete_watched(&request, &mut |bytes, new| {
                    if let Some(event) = progress.wrote(bytes, new) {
                        controller.event(&event);
                    }
                });
            self.written = match answer {
                Err(crate::provider::ProviderError::Timeout) => progress.bytes,
                _ => 0,
            };
            // What the model was writing says whether it needed more time or was going nowhere.
            if answer.is_err() && progress.bytes > 0 {
                self.journal(
                    "model.unfinished",
                    Json::object(vec![
                        ("turn", Json::count(self.turns as u64)),
                        ("bytes", Json::count(progress.bytes)),
                        ("text", Json::text(&progress.text)),
                    ]),
                )?;
            }
            if !answer
                .as_ref()
                .is_err_and(crate::provider::ProviderError::is_too_long)
            {
                return Ok(answer);
            }
            let Some(limit) = crate::context::shorten(&self.messages, self.config.context_limit)
            else {
                return Ok(answer);
            };
            self.config.context_limit = limit;
            self.journal(
                "context.shortened",
                Json::object(vec![("limit", Json::count(limit as u64))]),
            )?;
            self.controller.event(&EngineEvent::Shortened {
                limit: limit as u64,
            });
            request.messages = crate::context::fitted(&self.messages, limit);
        }
    }

    fn ask(&mut self) -> Result<Option<ModelResponse>, EngineError> {
        self.turns += 1;
        if let Some(reason) = self.cut.take() {
            self.host_note(crate::context::cut_note(&reason))?;
        }
        // Near the end of the budget the model is told to converge, once. An agent that knows
        // it is running out of room should record and finish, not start new work.
        let remaining_turns = self.config.max_turns.saturating_sub(self.turns);
        let remaining_calls = self.config.max_tool_calls.saturating_sub(self.calls);
        if (remaining_turns <= 2 || remaining_calls <= 4)
            && !self
                .messages
                .iter()
                .any(|message| message.content.starts_with("Budget notice:"))
        {
            self.host_note(format!(
                "Budget notice: {remaining_turns} model turns and {remaining_calls} tool calls remain. Converge: record what is established, keep the rest in the backlog, and finish."
            ))?;
        }
        if let Some(note) = crate::context::stalled_note(&self.messages) {
            self.host_note(note)?;
        }
        if self.scope.is_none()
            && let Some(note) = crate::context::planning_note(
                &self.messages,
                self.planning_limit(),
                !self.investigation.revisions.is_empty(),
            )
        {
            self.host_note(note)?;
        }
        let tools = self.allowed_tools();
        let names: Vec<String> = tools.iter().map(|tool| tool.name.clone()).collect();
        // What this request offers is what this turn's calls are held to (see `dispatch`).
        self.offered = Some(names.clone());
        let event = Event::ModelRequest {
            turn: self.turns as u64,
            messages: self.messages.len() as u64,
            tools: names.clone(),
        };
        self.journal(event.kind(), event.payload())?;
        self.controller.event(&EngineEvent::Turn {
            turn: self.turns as u64,
            tools: names,
        });
        let answer = self.complete(tools)?;
        match answer {
            Ok(response) => {
                let event = Event::ModelResponse {
                    content: response.content.clone(),
                    calls: calls_json(&response.tool_calls),
                    cut: response.cut.clone(),
                };
                self.journal(event.kind(), event.payload())?;
                if let Some(reason) = &response.cut {
                    self.controller.event(&EngineEvent::Cut {
                        reason: reason.clone(),
                    });
                }
                if let Some(text) = &response.content
                    && !text.trim().is_empty()
                {
                    self.controller
                        .event(&EngineEvent::Said { text: text.clone() });
                }
                Ok(Some(response))
            }
            Err(error) => {
                // A request nobody answered is not a turn the model had. `resume` counts the same way.
                self.turns -= 1;
                let written = match self.written {
                    0 => String::new(),
                    bytes => format!(
                        "; {bytes} bytes of a reply had come, so the server works and needs more time (--provider-timeout); the record has them as `model.unfinished`"
                    ),
                };
                self.failure = Some(format!("the provider did not answer: {error}{written}"));
                Ok(None)
            }
        }
    }

    /// Run one model call: idempotency first, then execution.
    fn run_call(&mut self, call: &ToolCall) -> Result<CallOutcome, EngineError> {
        match self.invocations.begin(&call.id) {
            Begin::Completed(result) => {
                let text = match &result {
                    Ok(output) => output.text.clone(),
                    Err(failure) => failure.model_text(),
                };
                self.journal(
                    "tool.replayed",
                    Json::object(vec![
                        ("call", Json::text(&call.id)),
                        ("text", Json::text(&text)),
                    ]),
                )?;
                self.messages.push(Message::tool(&call.id, text));
                return Ok(CallOutcome::Continue);
            }
            Begin::Interrupted => {
                let text = INTERRUPTED_TEXT.to_string();
                self.journal(
                    "tool.replayed",
                    Json::object(vec![
                        ("call", Json::text(&call.id)),
                        ("text", Json::text(&text)),
                    ]),
                )?;
                self.messages.push(Message::tool(&call.id, text));
                return Ok(CallOutcome::Continue);
            }
            Begin::Fresh => {}
        }
        if self.calls >= self.config.max_tool_calls {
            self.status = SessionStatus::BudgetExhausted;
            self.failure = Some("the tool-call budget ran out".to_string());
            return Ok(CallOutcome::Stop);
        }
        self.calls += 1;
        self.execute_call(call)
    }

    /// Execute one call: journal it, dispatch it, record what happened.
    fn execute_call(&mut self, call: &ToolCall) -> Result<CallOutcome, EngineError> {
        let name = call.name.clone();
        self.journal(
            "tool.requested",
            Json::object(vec![
                ("call", Json::text(&call.id)),
                ("name", Json::text(&name)),
                ("arguments", Json::text(&call.arguments)),
            ]),
        )?;
        self.journal(
            "tool.started",
            Json::object(vec![
                ("call", Json::text(&call.id)),
                ("name", Json::text(&name)),
            ]),
        )?;

        let changes = self.investigation.changes.len();
        let (outcome, delivered, requested) = self.dispatch(call);
        self.note_failures(call, &outcome, changes);
        self.note_path_outcome(call, &outcome);
        if let Some(request) = requested {
            self.raise_approval(request)?;
        }
        let (ok, text, artifacts, class) = match &outcome {
            Ok(output) => (
                true,
                output.text.clone(),
                output.artifacts.clone(),
                Option::None,
            ),
            Err(failure) => (
                false,
                failure.model_text(),
                Vec::new(),
                Some(failure.class.as_str().to_string()),
            ),
        };
        self.invocations.complete(&call.id, outcome.clone());
        let detail = match &outcome {
            Ok(output) => output.text.chars().take(400).collect::<String>(),
            Err(failure) => failure.message.chars().take(400).collect::<String>(),
        };
        let evidence_id = self
            .investigation
            .add_evidence("invocation", format!("{name}: {detail}"));
        self.investigation.keep_output(&evidence_id, &text);
        self.investigation
            .completed(&evidence_id, call, class.as_deref(), &text);
        self.journal(
            "tool.completed",
            Json::object(vec![
                ("call", Json::text(&call.id)),
                ("invocation", Json::text(&evidence_id)),
                ("name", Json::text(&name)),
                ("ok", Json::Bool(ok)),
                ("class", class.map_or(Json::Null, Json::text)),
                ("text", Json::text(&text)),
            ]),
        )?;
        for artifact in &artifacts {
            self.artifacts.push(artifact.clone());
            self.journal(
                "artifact.registered",
                Json::object(vec![
                    ("kind", Json::text(&artifact.kind)),
                    ("path", Json::text(&artifact.path)),
                    ("sha256", Json::text(&artifact.sha256)),
                    ("bytes", Json::count(artifact.bytes)),
                ]),
            )?;
        }
        self.controller.event(&EngineEvent::Tool {
            invocation: evidence_id.clone(),
            name: name.clone(),
            ok,
            detail: text.chars().take(200).collect(),
        });

        // The invocation id goes into the message the model reads, so a finding can cite the
        // call that produced the evidence. Every call gets its result delivered -- including a
        // denial that raises a question -- because an assistant tool call without its tool
        // message is not a transcript a provider can continue.
        self.messages
            .push(Message::tool(&call.id, format!("[{evidence_id}] {text}")));

        // A denial that names a permission gap becomes a question, not a dead end. The question
        // is journalled and rendered like any other approval.
        if let Err(failure) = &outcome
            && failure.class == crate::tools::result::ErrorClass::Denied
            && self.pending.is_none()
            && let Some(request) = Self::approval_for(call, failure)
        {
            self.raise_approval(request)?;
            return Ok(CallOutcome::NeedsApproval);
        }
        if delivered {
            return Ok(CallOutcome::Stop);
        }
        Ok(CallOutcome::Continue)
    }

    /// Record a question for the person: journal it, render it, and pause on it.
    fn raise_approval(&mut self, request: ApprovalRequest) -> Result<(), EngineError> {
        self.journal(
            "approval.requested",
            Json::object(vec![
                ("kind", Json::text(request.kind.as_str())),
                ("title", Json::text(&request.title)),
                ("detail", request.detail.clone()),
            ]),
        )?;
        self.controller.event(&EngineEvent::ApprovalRequested {
            kind: request.kind.as_str().to_string(),
            title: request.title.clone(),
            detail: request.detail.clone(),
        });
        self.pending = Some(request);
        Ok(())
    }

    /// The question a denial raises, when it is about permission.
    fn approval_for(
        call: &ToolCall,
        failure: &crate::tools::ToolFailure,
    ) -> Option<ApprovalRequest> {
        if !is_program(&call.name) {
            return None;
        }
        if !failure.message.contains("approved scope") {
            return None;
        }
        let program = requested_program(call);
        Some(ApprovalRequest {
            kind: ApprovalKind::ScopeExpansion,
            title: format!("allow running `{program}` in this session?"),
            detail: Json::object(vec![
                ("program", Json::text(program)),
                ("reason", Json::text(&failure.message)),
            ]),
        })
    }

    /// What the model is told when a plan is approved. A plan that names no program can still ask for one the
    /// session allows; live run 28 did not know that.
    fn approval_note(&self, version: u64, names_no_program: bool) -> String {
        let mut note = format!(
            "Plan version {version} is approved. The tools its scope permits are now available."
        );
        if names_no_program && !self.config.allow_exec.is_empty() {
            let _ = write!(
                note,
                " It named no program to run, so nothing it does can be measured yet. This session allows `{}`: call run_command when you need it, and the person is asked.",
                self.config.allow_exec.join("`, `")
            );
        }
        note
    }

    /// Apply an approved plan or an approved expansion.
    fn apply_approval(&mut self, request: &ApprovalRequest) -> Result<(), EngineError> {
        let detail = crate::json::fields(&request.detail);
        let program = detail
            .and_then(|fields| crate::json::field(fields, "program"))
            .and_then(Json::as_str)
            .map(str::to_string);
        if let Some(program) = program {
            let permitted = self.config.allow_exec.contains(&program);
            if !permitted {
                self.journal(
                    "approval.outside_the_ceiling",
                    Json::object(vec![("program", Json::text(&program))]),
                )?;
                // The ceiling is the user's configuration, not a decision this approval can
                // change. The investigation continues; the model is told the truth.
                self.host_note(format!(
                    "`{program}` is outside this session's configured permissions; it cannot be approved here. Continue with the configured programs."
                ))?;
                return Ok(());
            }
            let mut scope = self.scope.clone().unwrap_or_else(|| Scope {
                allow_exec: Vec::new(),
                allow_write: false,
                allow_network: false,
                network_hosts: Vec::new(),
                max_turns: self.config.max_turns as u64,
                max_tool_calls: self.config.max_tool_calls as u64,
                timeout_ms: self.config.total_timeout_ms,
            });
            if !scope.permits_exec(&program) {
                scope.allow_exec.push(program.clone());
            }
            self.scope = Some(scope.clone());
            self.investigation.scope = Some(scope);
            self.journal(
                "scope.expanded",
                Json::object(vec![("program", Json::text(&program))]),
            )?;
            self.host_note(format!(
                "The scope now permits `{program}`. You may call it again."
            ))?;
            self.bring_dependencies()?;
            return Ok(());
        }
        // A plan decision names its version. Approving "the first undecided revision" would
        // approve the wrong plan when two proposals are waiting.
        let named = detail
            .and_then(|fields| crate::json::field(fields, "version"))
            .and_then(Json::as_u64);
        let version =
            match named {
                Some(version)
                    if self.investigation.revisions.iter().any(|revision| {
                        revision.version == version && revision.decision.is_none()
                    }) =>
                {
                    Some(version)
                }
                Some(version) => {
                    self.journal(
                        "approval.version_not_pending",
                        Json::object(vec![("version", Json::count(version))]),
                    )?;
                    None
                }
                None => self
                    .investigation
                    .revisions
                    .iter()
                    .find(|revision| revision.decision.is_none())
                    .map(|revision| revision.version),
            };
        if let Some(version) = version {
            let scope = {
                let revision = self
                    .investigation
                    .revisions
                    .iter_mut()
                    .find(|revision| revision.version == version)
                    .expect("the revision is still there");
                revision.decision = Some(Decision::Approve);
                revision.scope = Some(revision.proposal.scope.as_scope());
                revision.scope.clone().expect("a scope was just set")
            };
            self.investigation.scope = Some(scope.clone());
            self.investigation.approved_version = Some(version);
            let names_no_program = scope.allow_exec.is_empty();
            self.scope = Some(scope);
            self.phase = Phase::Working;
            self.journal(
                "plan.decided",
                Json::object(vec![
                    ("version", Json::count(version)),
                    ("decision", Json::text("approve")),
                ]),
            )?;
            self.host_note(self.approval_note(version, names_no_program))?;
            self.bring_dependencies()?;
        }
        Ok(())
    }

    /// Keep the count of exact calls that failed, given how many changes there were before this one ran.
    fn note_failures(&mut self, call: &ToolCall, outcome: &ToolResult, changes: usize) {
        let altered = self.investigation.changes[changes..]
            .iter()
            .any(|change| change.before != change.after);
        if altered {
            forget_failures_a_change_may_cure(&mut self.failed_signatures);
        }
        if outcome.is_err() {
            let signature = call_signature(call);
            if self.failed_signatures.len() < 1024
                || self.failed_signatures.contains_key(&signature)
            {
                *self.failed_signatures.entry(signature).or_insert(0) += 1;
            }
        }
        if is_program(&call.name) {
            self.failed_signatures
                .retain(|signature, _| !signature.starts_with("finish:"));
        }
    }

    /// Keep the per-path count of "this path does not exist". A path that was missing and is then read or
    /// created successfully is no longer missing, so success clears it. `resume` rebuilds the same count
    /// from the journal, and the two must stay the same rule.
    fn note_path_outcome(&mut self, call: &ToolCall, outcome: &ToolResult) {
        let Some(key) = missing_path_key(call) else {
            return;
        };
        match outcome {
            Ok(_) => {
                self.failed_signatures.remove(&key);
            }
            Err(failure)
                if failure.class == crate::tools::result::ErrorClass::NotFound
                    && (self.failed_signatures.len() < 1024
                        || self.failed_signatures.contains_key(&key)) =>
            {
                *self.failed_signatures.entry(key).or_insert(0) += 1;
            }
            Err(_) => {}
        }
    }

    /// Why this call is answered without running the tool, if it is.
    fn answered_without_running(&self, call: &ToolCall) -> Option<crate::tools::ToolFailure> {
        // A tool the session permits but this request left out is not run. Leaving it out of the list is
        // all a server that builds a grammar from the list needs, and a server that does not can still be
        // sent the call: it must be refused, with the way forward, or "withheld" is only advice.
        if let Some(offered) = &self.offered
            && self.tool_permitted(&call.name)
            && !offered.contains(&call.name)
        {
            let reason = if self.planning_due() {
                "a plan is overdue: call `propose_plan` with what you have found"
            } else {
                "you called it on every one of your last turns: make a different call"
            };
            return Some(crate::tools::ToolFailure::new(
                crate::tools::result::ErrorClass::Denied,
                format!("`{}` is not offered this turn: {reason}", call.name),
            ));
        }
        let signature = call_signature(call);
        if let Some(count) = self.failed_signatures.get(&signature).copied()
            && count >= 2
        {
            return Some(crate::tools::ToolFailure::new(
                crate::tools::result::ErrorClass::InvalidArguments,
                format!(
                    "this exact call already failed {count} times; read the recorded failure and change the approach instead of repeating it"
                ),
            ));
        }
        if let Some(key) = missing_path_key(call)
            && let Some(count) = self.failed_signatures.get(&key).copied()
            && count >= MISSING_PATH_LIMIT
            && let path = key.trim_start_matches("missing-path:")
            // Whatever was counted, a path that is there now is not missing. In live run 27 a search that took
            // only directories had been counted against a file, and the model was kept from reading it.
            && !self.sandbox.resolve(path).is_ok_and(|found| found.exists())
        {
            return Some(crate::tools::ToolFailure::new(
                crate::tools::result::ErrorClass::NotFound,
                format!(
                    "`{path}` was reported missing {count} times already, so this attempt was not made. Paths are relative to the workspace root: read the earlier error (it names the file that was probably meant) or call list_files to see what exists"
                ),
            ));
        }
        None
    }

    /// Dispatch one call with the session attached.
    fn dispatch(&mut self, call: &ToolCall) -> (ToolResult, bool, Option<ApprovalRequest>) {
        if let Some(failure) = self.answered_without_running(call) {
            return (Err(failure), false, None);
        }
        let scope = self.scope.clone();
        let limits = self.limits();
        let can_answer = self.can_go_on();
        let deadline = self.deadline;
        let mut pending: Option<ApprovalRequest> = None;
        let mut delivered = false;
        let outcome = {
            let Engine {
                sandbox,
                config,
                investigation,
                record,
                cancel,
                registry,
                dependencies,
                ..
            } = self;
            let record_root = record.root().to_path_buf();
            let isolation_root = record_root.clone();
            let private_home = config.private_home.then(|| record_root.join("home"));
            let mut session = EngineSession {
                // Inside the view the home is always a private one.
                private_home: config.private_home
                    || config.isolation.mode == aporia_sandbox::IsolationMode::Enforce,
                installed: dependencies.sentences(),
                isolation: config.isolation.describe(),
                investigation,
                journal: record.journal_mut(),
                record_root,
                limits,
                pending: &mut pending,
                delivered: &mut delivered,
                can_answer,
            };
            let mut context = ToolContext::new(
                sandbox,
                &config.source,
                &config.instrument,
                scope.as_ref(),
                cancel,
            )
            .with_deadline(deadline)
            .with_dependencies(dependencies)
            .with_session(&mut session)
            .with_isolation(
                crate::isolation::IsolationSettings::new(config.isolation.clone(), &isolation_root)
                    .with_dependencies(dependencies),
            );
            if let Some(home) = private_home {
                // Created when first needed, so a resumed record that has none still gets one.
                let _ = std::fs::create_dir_all(&home);
                context = context.with_private_home(home);
            }
            crate::tools::dispatch(registry, &mut context, call)
        };
        (outcome, delivered, pending)
    }

    pub(crate) fn journal(&mut self, kind: &str, payload: Json) -> Result<(), EngineError> {
        self.record
            .journal_mut()
            .append(kind, payload)
            .map(|_| ())
            .map_err(EngineError::Record)
    }

    /// Whether the turn and call budgets leave room for more: what decides if a session that stopped can be
    /// continued, since a resume restores both.
    #[must_use]
    pub fn can_go_on(&self) -> bool {
        self.turns < self.config.max_turns && self.calls < self.config.max_tool_calls
    }

    fn budget_available(&mut self) -> bool {
        if self.status != SessionStatus::Active {
            return false;
        }
        if self.turns >= self.config.max_turns {
            self.failure = Some("the model-turn budget ran out".to_string());
            return false;
        }
        if self.calls >= self.config.max_tool_calls {
            self.failure = Some("the tool-call budget ran out".to_string());
            return false;
        }
        if Instant::now() >= self.deadline {
            self.failure = Some("the wall-clock budget ran out".to_string());
            return false;
        }
        true
    }
}

/// Whether a tool runs a program, whose outcome depends on the workspace and not only on its arguments.
pub(crate) fn is_program(name: &str) -> bool {
    matches!(
        name,
        "run_command"
            | "instrument_run"
            | "prove_model"
            | crate::tools::lean::NAME
            | crate::tools::library::NAME
            | crate::tools::inputs::NAME
    )
}

/// An exact call that failed twice is not made a third time, because it would fail again. After a file has
/// changed that is no longer known for a program, or for a `finish` that was refused over the change: the
/// check the host asks for must be one it lets the model run. `resume` applies the same rule.
pub(crate) fn forget_failures_a_change_may_cure(
    failed: &mut std::collections::BTreeMap<String, u32>,
) {
    failed.retain(|signature, _| {
        let name = signature.split(':').next().unwrap_or_default();
        !is_program(name) && name != "finish"
    });
}

/// The session the control tools act on.
struct EngineSession<'a> {
    private_home: bool,
    installed: Vec<String>,
    isolation: String,
    investigation: &'a mut Investigation,
    journal: &'a mut Journal,
    record_root: PathBuf,
    limits: ScopeLimits,
    pending: &'a mut Option<ApprovalRequest>,
    delivered: &'a mut bool,
    can_answer: bool,
}

impl Session for EngineSession<'_> {
    fn can_answer(&self) -> bool {
        self.can_answer
    }

    fn investigation(&mut self) -> &mut Investigation {
        self.investigation
    }

    fn journal(&mut self, kind: &str, payload: Json) -> Result<(), String> {
        self.journal
            .append(kind, payload)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn request_approval(&mut self, request: ApprovalRequest) {
        *self.pending = Some(request);
    }

    fn limits(&self) -> ScopeLimits {
        self.limits.clone()
    }

    fn private_home(&self) -> bool {
        self.private_home
    }

    fn installed(&self) -> Vec<String> {
        self.installed.clone()
    }

    fn isolation_summary(&self) -> String {
        self.isolation.clone()
    }

    fn deliver(&mut self, delivery: crate::orchestrator::Delivery) -> bool {
        self.investigation.delivery = Some(delivery);
        *self.delivered = true;
        true
    }

    fn write_record_text(&mut self, name: &str, text: &str) -> Result<(), String> {
        crate::record::write_text_at(&self.record_root, name, text)
            .map_err(|error| error.to_string())
    }
}

/// What one call did to the loop.
enum CallOutcome {
    Continue,
    Stop,
    NeedsApproval,
}

/// The identity of an exact call: its name and its arguments, byte for byte. Tool names carry
/// no colon, so the pair is unambiguous.
fn call_signature(call: &ToolCall) -> String {
    format!("{}:{}", call.name, call.arguments)
}

/// How many times a path may be reported missing before the next attempt at it is refused.
pub(crate) const MISSING_PATH_LIMIT: u32 = 2;

/// The key under which "this path does not exist" is counted: the call's `path` argument, whatever the
/// tool and whatever else differs. A real model (#87) re-read the same wrong path with a different line
/// range each time, so no two calls were identical and the exact-repeat guard never fired; the path is
/// what repeats.
pub(crate) fn missing_path_key(call: &ToolCall) -> Option<String> {
    let value = Json::parse(&call.arguments).ok()?;
    let path = crate::json::field(crate::json::fields(&value)?, "path")?.as_str()?;
    Some(format!("missing-path:{}", path.trim()))
}

/// The program a call asked for, if it named one.
fn requested_program(call: &ToolCall) -> String {
    let Ok(value) = Json::parse(&call.arguments) else {
        return String::new();
    };
    let Some(fields) = crate::json::fields(&value) else {
        return String::new();
    };
    match call.name.as_str() {
        "run_command" => crate::json::string_array(fields, "argv")
            .ok()
            .and_then(|argv| argv.first().cloned())
            .unwrap_or_default(),
        crate::tools::inputs::NAME => crate::json::optional_string(fields, "python")
            .ok()
            .flatten()
            .unwrap_or("python3")
            .to_string(),
        _ => String::new(),
    }
}

fn calls_json(calls: &[ToolCall]) -> Json {
    Json::Arr(
        calls
            .iter()
            .map(|call| {
                Json::object(vec![
                    ("id", Json::text(&call.id)),
                    ("name", Json::text(&call.name)),
                    // The arguments are journalled whole: a resume must be able to re-run a
                    // call that was requested but never started, byte for byte.
                    ("arguments", Json::text(&call.arguments)),
                ])
            })
            .collect(),
    )
}

/// What `sandbox.json` says about the copy.
pub(crate) fn copy_json(copy: &CopyReport) -> Json {
    let mut fields = vec![
        (
            "files",
            Json::Arr(
                copy.files
                    .iter()
                    .map(|file| {
                        Json::object(vec![
                            ("path", Json::text(&file.path)),
                            ("bytes", Json::count(file.bytes)),
                            ("sha256", Json::text(&file.sha256)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "ignored",
            Json::Arr(copy.ignored.iter().map(Json::text).collect()),
        ),
        ("total_bytes", Json::count(copy.total_bytes)),
    ];
    if !copy.left_out.is_empty() {
        fields.push((
            "left_out",
            Json::Arr(
                copy.left_out
                    .iter()
                    .map(|entry| {
                        Json::object(vec![
                            ("path", Json::text(&entry.path)),
                            ("reason", Json::text(&entry.reason)),
                        ])
                    })
                    .collect(),
            ),
        ));
    }
    Json::object(fields)
}

/// What is installed for the project, when the session is to give it to programs and may run any.
pub(crate) fn installed(
    config: &EngineConfig,
    copy: &CopyReport,
) -> crate::dependencies::Dependencies {
    if config.isolation.project_dependencies && !config.allow_exec.is_empty() {
        crate::dependencies::Dependencies::find(&config.source, copy, |name| {
            std::env::var(name).ok().filter(|value| !value.is_empty())
        })
    } else {
        crate::dependencies::Dependencies::default()
    }
}

fn opening_messages(
    config: &EngineConfig,
    inspection: &crate::inspect::Inspection,
    notes: &[String],
) -> Vec<Message> {
    let mut messages = vec![
        Message::system(crate::prompt::system_v2(
            &config.allow_exec,
            config.allow_write,
            config.isolation.ask_network,
        )),
        Message::user(crate::prompt::objective_v2(
            &config.objective,
            &config.source,
            inspection,
            !config.allow_exec.is_empty(),
        )),
    ];
    messages.extend(notes.iter().map(Message::user));
    messages
}

/// What is said before the investigation begins: what the copy lacks, and what programs will find installed.
fn opening_notes(
    copy: &CopyReport,
    included: &[String],
    dependencies: &crate::dependencies::Dependencies,
) -> Vec<String> {
    let mut notes: Vec<String> = left_out_note(copy).into_iter().collect();
    if !included.is_empty() {
        notes.push(format!(
            "In the workspace because the person asked for it: {}. Programs can use it. No tool shows it, and no \
             command should print it.",
            included
                .iter()
                .map(|name| format!("`{}`", one_line(name)))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let installed = dependencies.sentences();
    if !installed.is_empty() {
        notes.push(installed.join("\n"));
    }
    notes
}

/// What the model and the person are told about content the copy does not have; `None` when it has all.
fn left_out_note(copy: &CopyReport) -> Option<String> {
    const NAMED: usize = 12;
    if copy.left_out.is_empty() {
        return None;
    }
    let mut lines: Vec<String> = copy
        .left_out
        .iter()
        .take(NAMED)
        .map(|entry| format!("- {}: {}", one_line(&entry.path), entry.reason))
        .collect();
    if copy.left_out.len() > NAMED {
        lines.push(format!("- and {} more", copy.left_out.len() - NAMED));
    }
    Some(format!(
        "Not in the workspace, although the project has it:\n{}",
        lines.join("\n")
    ))
}
