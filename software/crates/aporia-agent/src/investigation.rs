//! The investigation's working state: proposals, tasks, evidence, findings and the backlog.
//!
//! Everything the model may cite lives here and is given an identity: an inspection fact (`F1`),
//! a tool invocation (`I1`), a planned task (`T1`), an experiment (`X1`). A citation that names
//! something this investigation never recorded is refused, which is what keeps a recommendation
//! attached to the work that produced it.
//!
//! The plan is a set of versions, not a single document: a revision is validated against the
//! evidence and the limits, and it only becomes permission when a person approves it.

use crate::json;
use crate::orchestrator::Delivery;
use crate::plan::{Finding, Gap};
use crate::scope::{ApprovalRequest, Decision, Risk, Scope};
use aporia_store::Json;
use std::collections::BTreeSet;

/// How far a planned task has got.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Skipped,
}

impl TaskStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "pending" => Ok(Self::Pending),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "skipped" => Ok(Self::Skipped),
            other => Err(format!("unknown task status `{other}`")),
        }
    }
}

/// One step the model intends to take, with the gap it serves.
#[derive(Clone, Debug, PartialEq)]
pub struct PlannedTask {
    pub id: String,
    pub title: String,
    pub question: String,
    pub gap_ids: Vec<String>,
    pub depends_on: Vec<String>,
    pub method: String,
    pub expected_evidence: String,
    pub success_criteria: String,
    pub estimated_cost: String,
    pub risk: String,
    pub status: TaskStatus,
}

impl PlannedTask {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("id", Json::text(&self.id)),
            ("title", Json::text(&self.title)),
            ("question", Json::text(&self.question)),
            (
                "gap_ids",
                Json::Arr(self.gap_ids.iter().map(Json::text).collect()),
            ),
            (
                "depends_on",
                Json::Arr(self.depends_on.iter().map(Json::text).collect()),
            ),
            ("method", Json::text(&self.method)),
            ("expected_evidence", Json::text(&self.expected_evidence)),
            ("success_criteria", Json::text(&self.success_criteria)),
            ("estimated_cost", Json::text(&self.estimated_cost)),
            ("risk", Json::text(&self.risk)),
            ("status", Json::text(self.status.as_str())),
        ])
    }

    /// Read a task back from its recorded form.
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let fields = json::fields(value).ok_or_else(|| "a task must be an object".to_string())?;
        json::only(
            fields,
            &[
                "id",
                "title",
                "question",
                "gap_ids",
                "depends_on",
                "method",
                "expected_evidence",
                "success_criteria",
                "estimated_cost",
                "risk",
                "status",
            ],
        )?;
        Ok(Self {
            id: json::string(fields, "id")?.to_string(),
            title: json::string(fields, "title")?.to_string(),
            question: json::string(fields, "question")?.to_string(),
            gap_ids: json::string_array(fields, "gap_ids")?,
            depends_on: json::string_array(fields, "depends_on")?,
            method: json::string(fields, "method")?.to_string(),
            expected_evidence: json::string(fields, "expected_evidence")?.to_string(),
            success_criteria: json::string(fields, "success_criteria")?.to_string(),
            estimated_cost: json::string(fields, "estimated_cost")?.to_string(),
            risk: json::string(fields, "risk")?.to_string(),
            status: TaskStatus::parse(json::string(fields, "status")?)?,
        })
    }
}

/// What a plan asks to be permitted to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeRequest {
    pub allow_exec: Vec<String>,
    pub allow_write: bool,
    /// Whether the plan asks for the host's network for the programs it runs.
    pub allow_network: bool,
    /// Or only these hosts (see [`Scope::network_hosts`]); never both.
    pub network_hosts: Vec<String>,
    pub max_turns: u64,
    pub max_tool_calls: u64,
    pub timeout_ms: u64,
}

impl ScopeRequest {
    /// The scope this request would grant, if it were approved.
    #[must_use]
    pub fn as_scope(&self) -> Scope {
        Scope {
            allow_exec: self.allow_exec.clone(),
            allow_write: self.allow_write,
            allow_network: self.allow_network,
            network_hosts: self.network_hosts.clone(),
            max_turns: self.max_turns,
            max_tool_calls: self.max_tool_calls,
            timeout_ms: self.timeout_ms,
        }
    }

    #[must_use]
    pub fn to_json(&self) -> Json {
        self.as_scope().to_json()
    }
}

/// A plan the model proposed, before any human looked at it.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub objective: String,
    pub gaps: Vec<Gap>,
    pub tasks: Vec<PlannedTask>,
    pub scope: ScopeRequest,
    pub success_criteria: String,
}

impl Proposal {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("objective", Json::text(&self.objective)),
            (
                "gaps",
                Json::Arr(self.gaps.iter().map(Gap::to_json).collect()),
            ),
            (
                "tasks",
                Json::Arr(self.tasks.iter().map(PlannedTask::to_json).collect()),
            ),
            ("scope", self.scope.to_json()),
            ("success_criteria", Json::text(&self.success_criteria)),
        ])
    }

    /// Read a proposal back from its recorded form.
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let fields =
            json::fields(value).ok_or_else(|| "a proposal must be an object".to_string())?;
        json::only(
            fields,
            &["objective", "gaps", "tasks", "scope", "success_criteria"],
        )?;
        let gaps = json::array(fields, "gaps")?
            .iter()
            .map(Gap::from_json)
            .collect::<Result<Vec<_>, _>>()?;
        let tasks = json::array(fields, "tasks")?
            .iter()
            .map(PlannedTask::from_json)
            .collect::<Result<Vec<_>, _>>()?;
        let scope_value = json::required(fields, "scope")?;
        let scope = Scope::from_json(scope_value)?;
        Ok(Self {
            objective: json::string(fields, "objective")?.to_string(),
            gaps,
            tasks,
            scope: ScopeRequest {
                allow_exec: scope.allow_exec,
                allow_write: scope.allow_write,
                allow_network: scope.allow_network,
                network_hosts: scope.network_hosts,
                max_turns: scope.max_turns,
                max_tool_calls: scope.max_tool_calls,
                timeout_ms: scope.timeout_ms,
            },
            success_criteria: json::string(fields, "success_criteria")?.to_string(),
        })
    }
}

/// One version of the plan and what was decided about it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanRevision {
    pub version: u64,
    pub proposal: Proposal,
    pub decision: Option<Decision>,
    /// The scope in force while this revision is approved.
    pub scope: Option<Scope>,
}

impl PlanRevision {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("version", Json::count(self.version)),
            ("proposal", self.proposal.to_json()),
            (
                "decision",
                self.decision
                    .map_or(Json::Null, |decision| Json::text(decision.as_str())),
            ),
            (
                "scope",
                self.scope.as_ref().map_or(Json::Null, Scope::to_json),
            ),
        ])
    }
}

/// Where an experiment stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExperimentStatus {
    Proposed,
    Approved,
    Ready,
    Running,
    Completed,
    Failed,
    Inconclusive,
    Blocked,
    Cancelled,
}

impl ExperimentStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Approved => "approved",
            Self::Ready => "ready",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Inconclusive => "inconclusive",
            Self::Blocked => "blocked",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "proposed" => Ok(Self::Proposed),
            "approved" => Ok(Self::Approved),
            "ready" => Ok(Self::Ready),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "inconclusive" => Ok(Self::Inconclusive),
            "blocked" => Ok(Self::Blocked),
            "cancelled" => Ok(Self::Cancelled),
            other => Err(format!("unknown experiment status `{other}`")),
        }
    }

    /// Whether the experiment ended. A failed experiment stays in the history.
    #[must_use]
    pub fn is_finished(self) -> bool {
        matches!(
            self,
            Self::Completed | Self::Failed | Self::Inconclusive | Self::Cancelled
        )
    }
}

/// One item of the improvement backlog: work that was identified, whether or not it ran.
#[derive(Clone, Debug, PartialEq)]
pub struct Experiment {
    pub id: String,
    pub title: String,
    pub question: String,
    pub reason: String,
    pub evidence: Vec<String>,
    pub priority: String,
    pub methodology: String,
    pub variables: Vec<String>,
    pub dependencies: Vec<String>,
    pub required_data: Vec<String>,
    pub expected_outcomes: String,
    pub metrics: Vec<String>,
    pub estimated_cost: String,
    pub success_criteria: String,
    pub risks: String,
    pub status: ExperimentStatus,
    /// What actually happened, once it ran.
    pub result: Option<String>,
    pub follow_up: Option<String>,
}

impl Experiment {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("id", Json::text(&self.id)),
            ("title", Json::text(&self.title)),
            ("question", Json::text(&self.question)),
            ("reason", Json::text(&self.reason)),
            (
                "evidence",
                Json::Arr(self.evidence.iter().map(Json::text).collect()),
            ),
            ("priority", Json::text(&self.priority)),
            ("methodology", Json::text(&self.methodology)),
            (
                "variables",
                Json::Arr(self.variables.iter().map(Json::text).collect()),
            ),
            (
                "dependencies",
                Json::Arr(self.dependencies.iter().map(Json::text).collect()),
            ),
            (
                "required_data",
                Json::Arr(self.required_data.iter().map(Json::text).collect()),
            ),
            ("expected_outcomes", Json::text(&self.expected_outcomes)),
            (
                "metrics",
                Json::Arr(self.metrics.iter().map(Json::text).collect()),
            ),
            ("estimated_cost", Json::text(&self.estimated_cost)),
            ("success_criteria", Json::text(&self.success_criteria)),
            ("risks", Json::text(&self.risks)),
            ("status", Json::text(self.status.as_str())),
            (
                "result",
                self.result.as_ref().map_or(Json::Null, Json::text),
            ),
            (
                "follow_up",
                self.follow_up.as_ref().map_or(Json::Null, Json::text),
            ),
        ])
    }

    /// Read a backlog item back from its recorded form.
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let fields =
            json::fields(value).ok_or_else(|| "an experiment must be an object".to_string())?;
        json::only(
            fields,
            &[
                "id",
                "title",
                "question",
                "reason",
                "evidence",
                "priority",
                "methodology",
                "variables",
                "dependencies",
                "required_data",
                "expected_outcomes",
                "metrics",
                "estimated_cost",
                "success_criteria",
                "risks",
                "status",
                "result",
                "follow_up",
            ],
        )?;
        Ok(Self {
            id: json::string(fields, "id")?.to_string(),
            title: json::string(fields, "title")?.to_string(),
            question: json::string(fields, "question")?.to_string(),
            reason: json::string(fields, "reason")?.to_string(),
            evidence: json::string_array(fields, "evidence")?,
            priority: json::string(fields, "priority")?.to_string(),
            methodology: json::string(fields, "methodology")?.to_string(),
            variables: json::string_array(fields, "variables")?,
            dependencies: json::string_array(fields, "dependencies")?,
            required_data: json::string_array(fields, "required_data")?,
            expected_outcomes: json::string(fields, "expected_outcomes")?.to_string(),
            metrics: json::string_array(fields, "metrics")?,
            estimated_cost: json::string(fields, "estimated_cost")?.to_string(),
            success_criteria: json::string(fields, "success_criteria")?.to_string(),
            risks: json::string(fields, "risks")?.to_string(),
            status: ExperimentStatus::parse(json::string(fields, "status")?)?,
            result: json::optional_string(fields, "result")?.map(str::to_string),
            follow_up: json::optional_string(fields, "follow_up")?.map(str::to_string),
        })
    }
}

/// One recorded piece of evidence the model may cite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub id: String,
    pub kind: String,
    pub detail: String,
}

impl Evidence {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("id", Json::text(&self.id)),
            ("kind", Json::text(&self.kind)),
            ("detail", Json::text(&self.detail)),
        ])
    }
}

/// What a change did to a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Created,
    Modified,
    Deleted,
}

impl ChangeKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Modified => "modified",
            Self::Deleted => "deleted",
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        match text {
            "created" => Ok(Self::Created),
            "modified" => Ok(Self::Modified),
            "deleted" => Ok(Self::Deleted),
            other => Err(format!("unknown change kind `{other}`")),
        }
    }
}

/// One change the agent made inside the workspace, with the identities before and after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub kind: ChangeKind,
    /// The digest before the change, when there was a file.
    pub before: Option<String>,
    /// The digest after the change, when there is one.
    pub after: Option<String>,
}

impl FileChange {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("path", Json::text(&self.path)),
            ("kind", Json::text(self.kind.as_str())),
            (
                "before",
                self.before.as_ref().map_or(Json::Null, Json::text),
            ),
            ("after", self.after.as_ref().map_or(Json::Null, Json::text)),
        ])
    }

    /// Read a change back from its recorded form.
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let fields = json::fields(value).ok_or_else(|| "a change must be an object".to_string())?;
        json::only(fields, &["path", "kind", "before", "after"])?;
        Ok(Self {
            path: json::string(fields, "path")?.to_string(),
            kind: ChangeKind::parse(json::string(fields, "kind")?)?,
            before: json::optional_string(fields, "before")?.map(str::to_string),
            after: json::optional_string(fields, "after")?.map(str::to_string),
        })
    }
}

/// The mutable state of one investigation.
#[derive(Clone, Debug, Default)]
pub struct Investigation {
    pub objective: String,
    pub revisions: Vec<PlanRevision>,
    pub approved_version: Option<u64>,
    pub scope: Option<Scope>,
    pub findings: Vec<Finding>,
    pub experiments: Vec<Experiment>,
    pub evidence: Vec<Evidence>,
    /// The full text of what each tool invocation returned, by evidence id. `Evidence::detail` keeps
    /// only the first 400 characters, which is too little to say whether a quantity is *absent* from a
    /// result. Held in memory only (the journal has the text and a resume rebuilds this from it); it is
    /// not part of `investigation.json`.
    pub outputs: std::collections::BTreeMap<String, String>,
    /// The decision the engine is waiting for, if any.
    pub pending_approval: Option<ApprovalRequest>,
    /// The model's closing delivery.
    pub delivery: Option<Delivery>,
    /// Every change the agent made in the workspace, with the digests before and after.
    pub changes: Vec<FileChange>,
    /// What the project's documentation says about the names in those changes; each was shown to the model once.
    pub passages: Vec<crate::passages::Passage>,
    /// What has been run since the last change. In memory only: a resume rebuilds it from the journal.
    pub ledger: crate::check::Ledger,
    /// What the model opened to read. In memory only, like the ledger.
    pub reading: crate::reading::Reading,
    /// The JSON objects programs printed, with the evidence id of the run. In memory only, like the ledger.
    pub printed: Vec<(String, Json)>,
    /// The successful calls by which the model wrote something. In memory only, like the ledger.
    pub written: std::collections::BTreeSet<String>,
    pub turns: u64,
    pub calls: u64,
}

/// The tools by which the model writes something: a file of the workspace, or its own notes.
const WRITES: &[&str] = &[
    "write_file",
    "edit_file",
    "delete_file",
    "revert_file",
    "propose_plan",
    "revise_plan",
    "record_finding",
    "propose_experiment",
    "update_experiment",
    "update_task",
];

impl Investigation {
    /// Record a change to the workspace. The only way one is added, so that what ran before it can never
    /// be taken for a check of it.
    pub fn apply_change(&mut self, change: FileChange) {
        // Writing the bytes that were already there leaves what ran as good as it was.
        let altered = change.before != change.after;
        let own = self
            .changes
            .iter()
            .find(|earlier| {
                crate::check::workspace_path(&earlier.path)
                    == crate::check::workspace_path(&change.path)
            })
            .is_some_and(|first| first.before.is_none());
        let tidied = change.after.is_none() && own && self.ledger.outlives_deletion(&change.path);
        self.changes.push(change);
        if altered && !tidied {
            self.ledger.changed();
        }
    }

    /// A tool call completed: what the host's own account keeps of it.
    pub fn completed(
        &mut self,
        invocation: &str,
        call: &crate::provider::ToolCall,
        class: Option<&str>,
        text: &str,
    ) {
        if call.name == "run_command"
            && let Some(object) = crate::check::printed_object(text)
        {
            self.printed.push((invocation.to_string(), object));
        }
        if class.is_none() && WRITES.contains(&call.name.as_str()) {
            self.written.insert(invocation.to_string());
        }
        if class.is_none() {
            self.reading.completed(&call.name, &call.arguments, text);
        }
        self.ledger.completed(invocation, call, class, text);
    }

    /// What the host says about the changes, wherever it says it: what was run since, and what it noticed.
    #[must_use]
    pub fn verdict(&self, workspace: &std::path::Path) -> String {
        std::iter::once(self.change_check().describe())
            .chain(self.edited_results(workspace))
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// The edited JSON files that hold something no program printed, although one printed that very set of
    /// names: a recorded result that was corrected by hand. One sentence each, for a person to judge.
    #[must_use]
    fn edited_results(&self, workspace: &std::path::Path) -> Vec<String> {
        crate::check::edited_results(&self.changes, &self.printed, |path| {
            std::fs::read_to_string(workspace.join(path)).ok()
        })
    }

    /// What the host can say about the workspace's changes.
    #[must_use]
    pub fn change_check(&self) -> crate::check::ChangeCheck {
        self.ledger.check(&self.changes)
    }

    /// Whether every one of these evidence ids is a call by which the model wrote something: a file of the
    /// workspace, or its own notes. None of them is an observation. In live run 28 a model wrote a script,
    /// never ran it, and reported what it "shows" with the writing of it as the evidence. A call that failed
    /// is an observation: it shows the failure.
    #[must_use]
    pub fn only_own_changes<'a>(&self, ids: impl IntoIterator<Item = &'a str>) -> bool {
        let mut ids = ids.into_iter().peekable();
        ids.peek().is_some() && ids.all(|id| self.written.contains(id))
    }

    /// Record an evidence item and return its id. Ids are `F<n>` for inspection facts, `I<n>`
    /// for tool invocations, `E<n>` for experiment outcomes.
    pub fn add_evidence(&mut self, kind: &str, detail: impl Into<String>) -> String {
        let prefix = match kind {
            "fact" => "F",
            "invocation" => "I",
            "experiment" => "E",
            _ => "N",
        };
        let count = self
            .evidence
            .iter()
            .filter(|item| item.id.starts_with(prefix))
            .count();
        let id = format!("{prefix}{}", count + 1);
        self.evidence.push(Evidence {
            id: id.clone(),
            kind: kind.to_string(),
            detail: detail.into(),
        });
        id
    }

    /// The most text the investigation keeps of one tool result, and of all of them together.
    pub const OUTPUT_KEPT: usize = 64 * 1024;
    pub const OUTPUTS_KEPT: usize = 16 * 1024 * 1024;

    /// Keep what an invocation returned, for [`Self::full_text`]. Beyond the per-result and the total
    /// limits the text is not kept, and a finding citing it is then simply not compared.
    pub fn keep_output(&mut self, id: &str, text: &str) {
        let held: usize = self.outputs.values().map(String::len).sum();
        if text.len() <= Self::OUTPUT_KEPT && held + text.len() <= Self::OUTPUTS_KEPT {
            self.outputs.insert(id.to_string(), text.to_string());
        }
    }

    /// The complete text of an evidence item, or `None` when it is not held (so nothing can be said
    /// about what it does not contain).
    #[must_use]
    pub fn full_text(&self, id: &str) -> Option<&str> {
        if let Some(text) = self.outputs.get(id) {
            return Some(text);
        }
        // A fact's `detail` is its whole text; an invocation's is a truncation.
        self.evidence
            .iter()
            .find(|item| item.id == id && item.kind == "fact")
            .map(|item| item.detail.as_str())
    }

    #[must_use]
    pub fn has_evidence(&self, id: &str) -> bool {
        self.evidence.iter().any(|item| item.id == id)
    }

    #[must_use]
    pub fn evidence_ids(&self) -> BTreeSet<&str> {
        self.evidence.iter().map(|item| item.id.as_str()).collect()
    }

    /// The tasks of the approved plan, with their current status.
    #[must_use]
    pub fn tasks(&self) -> Vec<&PlannedTask> {
        match self.approved_revision() {
            Some(revision) => revision.proposal.tasks.iter().collect(),
            None => Vec::new(),
        }
    }

    #[must_use]
    pub fn approved_revision(&self) -> Option<&PlanRevision> {
        let version = self.approved_version?;
        self.revisions
            .iter()
            .find(|revision| revision.version == version)
    }

    /// The next experiment id.
    #[must_use]
    pub fn next_experiment_id(&self) -> String {
        let count = self.experiments.len();
        format!("X{}", count + 1)
    }

    /// Add or replace a backlog item, keeping the history of finished work intact.
    pub fn upsert_experiment(&mut self, experiment: Experiment) {
        match self
            .experiments
            .iter_mut()
            .find(|item| item.id == experiment.id)
        {
            Some(existing) => {
                // A finished experiment keeps its outcome when the model only updates its text.
                if experiment.status == ExperimentStatus::Proposed && existing.status.is_finished()
                {
                    let result = existing.result.clone();
                    let follow_up = existing.follow_up.clone();
                    let status = existing.status;
                    *existing = experiment;
                    existing.result = result;
                    existing.follow_up = follow_up;
                    existing.status = status;
                    return;
                }
                *existing = experiment;
            }
            None => self.experiments.push(experiment),
        }
    }

    #[must_use]
    pub fn experiment(&self, id: &str) -> Option<&Experiment> {
        self.experiments.iter().find(|item| item.id == id)
    }

    pub fn experiment_mut(&mut self, id: &str) -> Option<&mut Experiment> {
        self.experiments.iter_mut().find(|item| item.id == id)
    }

    /// The backlog, most useful to do next first.
    ///
    /// The order is a fixed list of keys, each applied only to what the one before left tied, and every
    /// key is read from the record, never judged:
    ///
    /// 1. unfinished work before finished work;
    /// 2. the priority the model gave (`critical`, `high`, `recommended`, `exploratory`, then anything
    ///    else) — still the model's claim, which is why it is only the first of several keys;
    /// 3. work that can start before work that cannot: an experiment marked `blocked`, or one whose
    ///    `dependencies` name another experiment in this backlog that has not finished, comes after one
    ///    that is free to run (a dependency that names no experiment here is prose and blocks nothing);
    /// 4. the experiment that cites more distinct evidence, because it is anchored to more of what was
    ///    observed;
    /// 5. the earlier-proposed experiment (`X2` before `X10`), so the order is total and never depends on
    ///    the order the records happen to be held in.
    ///
    /// `estimated_cost` is free text and is deliberately not used: ranking on a string nobody can
    /// compare would be ranking on the model's tone.
    #[must_use]
    pub fn ranked_experiments(&self) -> Vec<&Experiment> {
        let mut items: Vec<&Experiment> = self.experiments.iter().collect();
        items.sort_by_cached_key(|item| {
            (
                item.status.is_finished(),
                priority_rank(&item.priority),
                self.is_held_back(item),
                std::cmp::Reverse(distinct(&item.evidence)),
                id_order(&item.id),
            )
        });
        items
    }

    /// Whether an unfinished experiment cannot start yet. A finished one is never held back: it is
    /// history, and its dependencies no longer matter.
    fn is_held_back(&self, item: &Experiment) -> bool {
        if item.status.is_finished() {
            return false;
        }
        item.status == ExperimentStatus::Blocked
            || item.dependencies.iter().any(|name| {
                self.experiment(name)
                    .is_some_and(|other| other.id != item.id && !other.status.is_finished())
            })
    }

    #[must_use]
    pub fn to_json(&self) -> Json {
        let mut fields = vec![
            ("objective", Json::text(&self.objective)),
            (
                "revisions",
                Json::Arr(self.revisions.iter().map(PlanRevision::to_json).collect()),
            ),
            (
                "approved_version",
                self.approved_version.map_or(Json::Null, Json::count),
            ),
            (
                "scope",
                self.scope.as_ref().map_or(Json::Null, Scope::to_json),
            ),
            (
                "findings",
                Json::Arr(self.findings.iter().map(Finding::to_json).collect()),
            ),
            (
                "experiments",
                Json::Arr(self.experiments.iter().map(Experiment::to_json).collect()),
            ),
            (
                "evidence",
                Json::Arr(self.evidence.iter().map(Evidence::to_json).collect()),
            ),
            (
                "delivery",
                self.delivery.as_ref().map_or(Json::Null, Delivery::to_json),
            ),
            (
                "changes",
                Json::Arr(self.changes.iter().map(FileChange::to_json).collect()),
            ),
            ("turns", Json::count(self.turns)),
            ("calls", Json::count(self.calls)),
        ];
        // Only when something was changed, so the record of an investigation that changed nothing is what
        // it always was.
        if !self.changes.is_empty() {
            fields.push(("change_check", self.change_check().to_json()));
        }
        if !self.passages.is_empty() {
            let passages = self.passages.iter().map(crate::passages::Passage::to_json);
            fields.push(("documentation", Json::Arr(passages.collect())));
        }
        Json::object(fields)
    }
}

/// How many different pieces of evidence an experiment cites.
fn distinct(evidence: &[String]) -> usize {
    let mut seen: Vec<&str> = evidence.iter().map(String::as_str).collect();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

/// `X2` before `X10`: the number first, the whole text only to break a tie between odd ids.
fn id_order(id: &str) -> (u64, String) {
    let digits: String = id.chars().filter(char::is_ascii_digit).collect();
    (digits.parse().unwrap_or(u64::MAX), id.to_string())
}

fn priority_rank(priority: &str) -> u8 {
    match priority {
        "critical" => 0,
        "high" => 1,
        "recommended" => 2,
        "exploratory" => 3,
        _ => 4,
    }
}

/// The risk a task carries, used to decide whether a revision needs a new approval.
#[must_use]
pub fn proposal_risk(proposal: &Proposal) -> Risk {
    if proposal.scope.allow_exec.is_empty() && !proposal.scope.allow_write {
        Risk::ReadOnly
    } else if proposal.scope.allow_exec.is_empty() {
        Risk::WorkspaceWrite
    } else {
        Risk::Execute
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scope::ScopeLimits;

    fn proposal() -> Proposal {
        Proposal {
            objective: "improve the integration rule".to_string(),
            gaps: vec![Gap {
                id: "G1".to_string(),
                title: "no convergence study".to_string(),
                priority: crate::plan::Priority::High,
                why: "the bias is unmeasured".to_string(),
                condition: "an error estimate exists but no study".to_string(),
                evidence: vec!["F1".to_string()],
            }],
            tasks: vec![PlannedTask {
                id: "T1".to_string(),
                title: "measure the error".to_string(),
                question: "does the error shrink as expected?".to_string(),
                gap_ids: vec!["G1".to_string()],
                depends_on: Vec::new(),
                method: "run the sweep".to_string(),
                expected_evidence: "a table of errors".to_string(),
                success_criteria: "the error falls below 1e-6".to_string(),
                estimated_cost: "one minute".to_string(),
                risk: "low".to_string(),
                status: TaskStatus::Pending,
            }],
            scope: ScopeRequest {
                allow_exec: vec!["python".to_string()],
                allow_write: false,
                allow_network: false,
                network_hosts: Vec::new(),
                max_turns: 8,
                max_tool_calls: 16,
                timeout_ms: 60_000,
            },
            success_criteria: "the error is characterised".to_string(),
        }
    }

    #[test]
    fn evidence_ids_are_unique_per_kind() {
        let mut investigation = Investigation::default();
        assert_eq!(investigation.add_evidence("fact", "a file"), "F1");
        assert_eq!(investigation.add_evidence("fact", "another file"), "F2");
        assert_eq!(investigation.add_evidence("invocation", "a call"), "I1");
        assert!(investigation.has_evidence("F2"));
        assert!(!investigation.has_evidence("F3"));
    }

    #[test]
    fn the_scope_a_request_would_grant_is_checked_against_the_ceilings() {
        let request = proposal().scope;
        let limits = ScopeLimits {
            allow_exec: vec!["python".to_string()],
            allow_write: false,
            allow_network: false,
            max_turns: 8,
            max_tool_calls: 16,
            timeout_ms: 60_000,
        };
        assert!(request.as_scope().within(&limits).is_ok());
        let closed = ScopeLimits {
            allow_exec: Vec::new(),
            ..limits
        };
        assert!(request.as_scope().within(&closed).is_err());
    }

    #[test]
    fn a_finished_experiment_keeps_its_outcome_when_only_its_text_is_updated() {
        let mut investigation = Investigation::default();
        let mut experiment = Experiment {
            id: "X1".to_string(),
            title: "a sweep".to_string(),
            question: "does it converge?".to_string(),
            reason: "never measured".to_string(),
            evidence: vec!["F1".to_string()],
            priority: "high".to_string(),
            methodology: "run it".to_string(),
            variables: Vec::new(),
            dependencies: Vec::new(),
            required_data: Vec::new(),
            expected_outcomes: "smaller error".to_string(),
            metrics: Vec::new(),
            estimated_cost: "a minute".to_string(),
            success_criteria: "error < 1e-6".to_string(),
            risks: "none".to_string(),
            status: ExperimentStatus::Completed,
            result: Some("the error fell to 3e-7".to_string()),
            follow_up: None,
        };
        investigation.upsert_experiment(experiment.clone());
        experiment.status = ExperimentStatus::Proposed;
        experiment.title = "a better worded sweep".to_string();
        experiment.result = None;
        investigation.upsert_experiment(experiment);
        let stored = investigation.experiment("X1").expect("X1");
        assert_eq!(stored.title, "a better worded sweep");
        assert_eq!(
            stored.result.as_deref(),
            Some("the error fell to 3e-7"),
            "a finished experiment lost its outcome"
        );
        assert_eq!(stored.status, ExperimentStatus::Completed);
    }

    #[test]
    fn the_backlog_ranks_unfinished_work_first() {
        let mut investigation = Investigation::default();
        for (id, priority, status) in [
            ("X1", "exploratory", ExperimentStatus::Completed),
            ("X2", "critical", ExperimentStatus::Proposed),
            ("X3", "high", ExperimentStatus::Failed),
        ] {
            investigation.upsert_experiment(Experiment {
                id: id.to_string(),
                title: id.to_string(),
                question: "q".to_string(),
                reason: "r".to_string(),
                evidence: Vec::new(),
                priority: priority.to_string(),
                methodology: "m".to_string(),
                variables: Vec::new(),
                dependencies: Vec::new(),
                required_data: Vec::new(),
                expected_outcomes: "e".to_string(),
                metrics: Vec::new(),
                estimated_cost: "c".to_string(),
                success_criteria: "s".to_string(),
                risks: "none".to_string(),
                status,
                result: None,
                follow_up: None,
            });
        }
        let ranked: Vec<&str> = investigation
            .ranked_experiments()
            .iter()
            .map(|item| item.id.as_str())
            .collect();
        assert_eq!(ranked, vec!["X2", "X3", "X1"]);
    }

    fn experiment(id: &str, priority: &str, status: ExperimentStatus) -> Experiment {
        Experiment {
            id: id.to_string(),
            title: id.to_string(),
            question: "q".to_string(),
            reason: "r".to_string(),
            evidence: Vec::new(),
            priority: priority.to_string(),
            methodology: "m".to_string(),
            variables: Vec::new(),
            dependencies: Vec::new(),
            required_data: Vec::new(),
            expected_outcomes: "e".to_string(),
            metrics: Vec::new(),
            estimated_cost: "c".to_string(),
            success_criteria: "s".to_string(),
            risks: "none".to_string(),
            status,
            result: None,
            follow_up: None,
        }
    }

    fn order(items: Vec<Experiment>) -> Vec<String> {
        let mut investigation = Investigation::default();
        for item in items {
            investigation.upsert_experiment(item);
        }
        investigation
            .ranked_experiments()
            .iter()
            .map(|item| item.id.clone())
            .collect()
    }

    #[test]
    fn work_that_can_start_comes_before_work_that_waits_at_the_same_priority() {
        let mut waits = experiment("X1", "high", ExperimentStatus::Proposed);
        waits.dependencies = vec!["X2".to_string()];
        let free = experiment("X2", "high", ExperimentStatus::Proposed);
        let marked = experiment("X3", "high", ExperimentStatus::Blocked);
        assert_eq!(order(vec![waits, marked, free]), ["X2", "X1", "X3"]);
    }

    #[test]
    fn a_finished_dependency_no_longer_holds_work_back_and_prose_never_does() {
        let mut after_done = experiment("X1", "high", ExperimentStatus::Proposed);
        after_done.dependencies = vec!["X2".to_string(), "the vendor's answer".to_string()];
        let done = experiment("X2", "high", ExperimentStatus::Completed);
        let rival = experiment("X3", "high", ExperimentStatus::Proposed);
        // X1 and X3 are both free, so the earlier id decides; X2 is finished and comes last.
        assert_eq!(order(vec![after_done, done, rival]), ["X1", "X3", "X2"]);
    }

    #[test]
    fn priority_still_outranks_readiness_and_evidence_breaks_the_rest() {
        let mut critical_but_waiting = experiment("X1", "critical", ExperimentStatus::Proposed);
        critical_but_waiting.dependencies = vec!["X2".to_string()];
        let free_but_minor = experiment("X2", "exploratory", ExperimentStatus::Proposed);
        let mut anchored = experiment("X4", "recommended", ExperimentStatus::Proposed);
        anchored.evidence = vec!["I1".to_string(), "I1".to_string(), "F2".to_string()];
        let unanchored = experiment("X3", "recommended", ExperimentStatus::Proposed);
        assert_eq!(
            order(vec![
                free_but_minor,
                unanchored,
                anchored,
                critical_but_waiting
            ]),
            ["X1", "X4", "X3", "X2"],
            "duplicate citations count once; more distinct evidence wins a tie"
        );
    }

    #[test]
    fn ids_are_compared_as_numbers_and_a_self_reference_blocks_nothing() {
        let mut selfish = experiment("X10", "high", ExperimentStatus::Proposed);
        selfish.dependencies = vec!["X10".to_string()];
        let earlier = experiment("X2", "high", ExperimentStatus::Proposed);
        assert_eq!(order(vec![selfish, earlier]), ["X2", "X10"]);
    }
}
