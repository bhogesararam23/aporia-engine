//! The tools that act on the investigation rather than on the project.
//!
//! Proposing a plan, revising it, recording a finding, keeping the experiment backlog, marking
//! a task done and closing the delivery all go through the same registry as reading a file or
//! running a command: the model names one, the host validates it against what this investigation
//! actually recorded, and the decision is journalled. A plan becomes permission only when a
//! person approves it, and an approval that expands the scope says so explicitly.

use super::result::{ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::investigation::{
    Experiment, ExperimentStatus, PlannedTask, Proposal, ScopeRequest, TaskStatus,
};
use crate::json;
use crate::plan::{Finding, Gap, Priority, parse_finding};
use crate::scope::{ApprovalKind, ApprovalRequest, Risk, Scope, validate_program};
use aporia_store::Json;
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write as _;

const OUTPUT_LIMIT: usize = 16 * 1024;
const MAX_GAPS: usize = 16;
const MAX_TASKS: usize = 32;
const MAX_TEXT: usize = 4096;
const MAX_LIST: usize = 32;

/// The fields each part of a plan takes. The schema below and the parsers read these same lists, and a
/// test holds the schema's property names to them, so a field cannot be added to one and not the other.
const PLAN_FIELDS: [&str; 5] = ["objective", "gaps", "tasks", "scope", "success_criteria"];
const GAP_FIELDS: [&str; 6] = ["id", "title", "priority", "why", "condition", "evidence"];
const TASK_FIELDS: [&str; 10] = [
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
];
const SCOPE_FIELDS: [&str; 7] = [
    "allow_exec",
    "allow_write",
    "allow_network",
    "network_hosts",
    "max_turns",
    "max_tool_calls",
    "timeout_ms",
];

/// The argument schema of `propose_plan` and `revise_plan`, spelled out to the field. It carries no
/// `maxLength` or `maxItems`: llama.cpp compiles a tool's schema into a grammar and expands a length bound
/// into nested repetitions, and `"maxLength":4096` exceeded its recursion limit, so the server aborted
/// mid-run (found by the first live run with this schema). The parsers still enforce every bound.
///
/// It used to say only `"items":{"type":"object"}` for the gaps and the tasks and `"type":"object"` for the
/// scope, which left a model to guess the field names from the prose of the prompt. Two different models
/// (Qwen3-4B and Qwen3-30B-A3B) both guessed `description` for a gap in their first plan, and a server that
/// builds a grammar from the schema (`llama.cpp` does, for tool calls) could not have refused it. With the
/// fields named, such a server cannot produce an unknown one, and a model that reads the schema is told.
const PLAN_SCHEMA: &str = concat!(
    r#"{"type":"object","properties":{"#,
    r#""objective":{"type":"string","minLength":1,"description":"what the investigation is to find out or change"},"#,
    r#""gaps":{"type":"array","minItems":1,"description":"what the project does not yet know or has wrong, each backed by evidence already recorded","items":{"type":"object","properties":{"#,
    r#""id":{"type":"string","minLength":1,"description":"a short unique id such as G1: letters, digits, _ and - only"},"#,
    r#""title":{"type":"string","minLength":1},"#,
    r#""priority":{"type":"string","enum":["critical","high","recommended","exploratory"]},"#,
    r#""why":{"type":"string","minLength":1,"description":"why this gap matters"},"#,
    r#""condition":{"type":"string","minLength":1,"description":"the observable condition in the project that shows the gap"},"#,
    r#""evidence":{"type":"array","minItems":1,"items":{"type":"string"},"description":"evidence ids the investigation already recorded, such as F1 or I2"}"#,
    r#"},"required":["id","title","priority","why","condition","evidence"],"additionalProperties":false}},"#,
    r#""tasks":{"type":"array","minItems":1,"description":"ordered steps, each serving at least one gap","items":{"type":"object","properties":{"#,
    r#""id":{"type":"string","minLength":1,"description":"a short unique id such as T1: letters, digits, _ and - only"},"#,
    r#""title":{"type":"string","minLength":1},"#,
    r#""question":{"type":"string","minLength":1,"description":"what this step answers"},"#,
    r#""gap_ids":{"type":"array","minItems":1,"items":{"type":"string"},"description":"ids of the gaps above that this step serves"},"#,
    r#""depends_on":{"type":"array","items":{"type":"string"},"description":"ids of tasks that must finish first; empty for none"},"#,
    r#""method":{"type":"string","minLength":1},"#,
    r#""expected_evidence":{"type":"string","minLength":1},"#,
    r#""success_criteria":{"type":"string","minLength":1},"#,
    r#""estimated_cost":{"type":"string","minLength":1},"#,
    r#""risk":{"type":"string","minLength":1}"#,
    r#"},"required":["id","title","question","gap_ids","depends_on","method","expected_evidence","success_criteria","estimated_cost","risk"],"additionalProperties":false}},"#,
    r#""scope":{"type":"object","description":"the permissions the plan needs; a person approves them, and the session's ceilings still apply","properties":{"#,
    r#""allow_exec":{"type":"array","items":{"type":"string"},"description":"bare program names a task may run, such as python3; empty for none"},"#,
    r#""allow_write":{"type":"boolean","description":"whether a task may change files in the workspace copy"},"#,
    r#""allow_network":{"type":"boolean","description":"the host's whole network for the programs; prefer network_hosts, and never both"},"#,
    r#""network_hosts":{"type":"array","items":{"type":"string"},"description":"only these hosts for the programs, such as crates.io or *.crates.io, or @rust, @python, @node or @go for a toolchain's default registry; used with --ask-network"},"#,
    r#""max_turns":{"type":"integer","minimum":1},"#,
    r#""max_tool_calls":{"type":"integer","minimum":1},"#,
    r#""timeout_ms":{"type":"integer","minimum":1}"#,
    r#"},"required":["allow_exec","allow_write","max_turns","max_tool_calls","timeout_ms"],"additionalProperties":false},"#,
    r#""success_criteria":{"type":"string","minLength":1,"description":"how a person will know the plan worked"}"#,
    r#"},"required":["objective","gaps","tasks","scope","success_criteria"],"additionalProperties":false}"#
);

/// Register the control tools.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(ProposePlan::new()))?;
    registry.register(Box::new(RevisePlan::new()))?;
    registry.register(Box::new(RecordFinding::new()))?;
    registry.register(Box::new(ProposeExperiment::new()))?;
    registry.register(Box::new(UpdateExperiment::new()))?;
    registry.register(Box::new(UpdateTask::new()))?;
    registry.register(Box::new(Finish::new()))?;
    Ok(())
}

fn text(fields: &json::Fields, key: &str) -> Result<String, ToolFailure> {
    let value = json::string(fields, key)?;
    if value.trim().is_empty() {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("field `{key}` must not be empty"),
        ));
    }
    if value.len() > MAX_TEXT {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("field `{key}` is longer than {MAX_TEXT} characters"),
        ));
    }
    Ok(value.to_string())
}

/// A list a plan carries has at most [`MAX_LIST`] items. The schema used to say so (`maxItems`) and no
/// longer does, because a grammar compiler expands the bound (see [`PLAN_SCHEMA`]), so the parsers do.
fn bounded(values: Vec<String>, key: &str) -> Result<Vec<String>, ToolFailure> {
    if values.len() > MAX_LIST {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("field `{key}` has more than {MAX_LIST} items"),
        ));
    }
    Ok(values)
}

fn list(fields: &json::Fields, key: &str) -> Result<Vec<String>, ToolFailure> {
    let values = json::string_array(fields, key)?;
    if values.len() > MAX_LIST {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("field `{key}` has more than {MAX_LIST} items"),
        ));
    }
    for value in &values {
        if value.trim().is_empty() || value.len() > MAX_TEXT {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("field `{key}` has an empty or too-long item"),
            ));
        }
    }
    Ok(values)
}

fn parse_proposal(
    arguments: &Json,
    known: &BTreeSet<&str>,
    limits: &crate::scope::ScopeLimits,
) -> Result<Proposal, ToolFailure> {
    let fields = json::fields(arguments).ok_or_else(|| {
        ToolFailure::new(ErrorClass::InvalidArguments, "the plan must be an object")
    })?;
    json::only(fields, &PLAN_FIELDS).map_err(ToolFailure::from)?;
    let objective = text(fields, "objective")?;
    let success_criteria = text(fields, "success_criteria")?;

    let gaps = json::array(fields, "gaps")
        .map_err(ToolFailure::from)?
        .iter()
        .enumerate()
        .map(|(index, value)| {
            parse_gap(value, known).map_err(|failure| {
                ToolFailure::new(
                    ErrorClass::InvalidArguments,
                    format!("gaps[{index}]: {}", failure.message),
                )
            })
        })
        .collect::<Result<Vec<Gap>, ToolFailure>>()?;
    if gaps.is_empty() || gaps.len() > MAX_GAPS {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("a plan needs 1 to {MAX_GAPS} gaps"),
        ));
    }
    let gap_ids: BTreeSet<&str> = gaps.iter().map(|gap| gap.id.as_str()).collect();
    if gap_ids.len() != gaps.len() {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            "the gap ids are not unique",
        ));
    }

    let tasks = json::array(fields, "tasks")
        .map_err(ToolFailure::from)?
        .iter()
        .enumerate()
        .map(|(index, value)| {
            parse_task(value, &gap_ids).map_err(|failure| {
                ToolFailure::new(
                    ErrorClass::InvalidArguments,
                    format!("tasks[{index}]: {}", failure.message),
                )
            })
        })
        .collect::<Result<Vec<PlannedTask>, ToolFailure>>()?;
    if tasks.is_empty() || tasks.len() > MAX_TASKS {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("a plan needs 1 to {MAX_TASKS} tasks"),
        ));
    }
    let task_ids: BTreeSet<&str> = tasks.iter().map(|task| task.id.as_str()).collect();
    if task_ids.len() != tasks.len() {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            "the task ids are not unique",
        ));
    }
    check_cycles(&tasks)?;

    let scope = parse_scope(fields)?;
    scope
        .as_scope()
        .within(limits)
        .map_err(|reason| ToolFailure::new(ErrorClass::Denied, reason))?;

    Ok(Proposal {
        objective,
        gaps,
        tasks,
        scope,
        success_criteria,
    })
}

fn parse_gap(value: &Json, known: &BTreeSet<&str>) -> Result<Gap, ToolFailure> {
    let fields = json::fields(value).ok_or_else(|| "a gap must be an object".to_string())?;
    json::only(fields, &GAP_FIELDS)?;
    let priority_text = json::string(fields, "priority")?;
    let priority = Priority::parse(priority_text).ok_or_else(|| {
        format!("priority `{priority_text}` is not one of critical, high, recommended, exploratory")
    })?;
    let evidence = bounded(json::string_array(fields, "evidence")?, "evidence")?;
    if evidence.is_empty() {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            "a gap must cite at least one piece of evidence",
        ));
    }
    for reference in &evidence {
        if !known.contains(reference.as_str()) {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("`{reference}` is not evidence this investigation recorded"),
            ));
        }
    }
    Ok(Gap {
        id: identifier(fields, "id")?,
        title: text(fields, "title")?,
        priority,
        why: text(fields, "why")?,
        condition: text(fields, "condition")?,
        evidence,
    })
}

fn parse_task(value: &Json, gap_ids: &BTreeSet<&str>) -> Result<PlannedTask, ToolFailure> {
    let fields = json::fields(value).ok_or_else(|| "a task must be an object".to_string())?;
    json::only(fields, &TASK_FIELDS)?;
    let gap_refs = bounded(json::string_array(fields, "gap_ids")?, "gap_ids")?;
    if gap_refs.is_empty() {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            "a task must serve a gap",
        ));
    }
    for reference in &gap_refs {
        if !gap_ids.contains(reference.as_str()) {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("`{reference}` is not a gap the plan defines"),
            ));
        }
    }
    let depends_on = bounded(json::string_array(fields, "depends_on")?, "depends_on")?;
    for reference in &depends_on {
        if reference == json::string(fields, "id")? {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                "a task cannot depend on itself",
            ));
        }
    }
    Ok(PlannedTask {
        id: identifier(fields, "id")?,
        title: text(fields, "title")?,
        question: text(fields, "question")?,
        gap_ids: gap_refs,
        depends_on,
        method: text(fields, "method")?,
        expected_evidence: text(fields, "expected_evidence")?,
        success_criteria: text(fields, "success_criteria")?,
        estimated_cost: text(fields, "estimated_cost")?,
        risk: text(fields, "risk")?,
        status: TaskStatus::Pending,
    })
}

fn identifier(fields: &json::Fields, key: &str) -> Result<String, ToolFailure> {
    let value = json::string(fields, key)?;
    if value.is_empty() || value.len() > 64 {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("field `{key}` must be 1 to 64 characters"),
        ));
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("field `{key}` may contain only letters, digits, `_` and `-`"),
        ));
    }
    Ok(value.to_string())
}

fn check_cycles(tasks: &[PlannedTask]) -> Result<(), ToolFailure> {
    let ids: BTreeSet<&str> = tasks.iter().map(|task| task.id.as_str()).collect();
    let mut remaining: VecDeque<&PlannedTask> = tasks.iter().collect();
    let mut resolved: BTreeSet<&str> = BTreeSet::new();
    while !remaining.is_empty() {
        let mut progressed = false;
        let mut next = VecDeque::new();
        for task in remaining {
            let ready = task
                .depends_on
                .iter()
                .all(|dependency| resolved.contains(dependency.as_str()));
            if ready {
                resolved.insert(task.id.as_str());
                progressed = true;
            } else {
                next.push_back(task);
            }
        }
        remaining = next;
        if !progressed {
            let names: Vec<&str> = remaining.iter().map(|task| task.id.as_str()).collect();
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!(
                    "the tasks have a dependency cycle through {}",
                    names.join(", ")
                ),
            ));
        }
    }
    for task in tasks {
        for dependency in &task.depends_on {
            if !ids.contains(dependency.as_str()) {
                return Err(ToolFailure::new(
                    ErrorClass::InvalidArguments,
                    format!("task `{dependency}` is not defined by the plan"),
                ));
            }
        }
    }
    Ok(())
}

/// The detail a plan approval carries: the version it decides, and the plan itself. The version
/// is what the engine approves -- with two proposals waiting, the decision must name the one it
/// is about, never "the first undecided".
/// What the person is shown with a plan: the plan, and what a program it runs will inherit.
fn approval_detail(
    version: u64,
    proposal: &Proposal,
    private_home: bool,
    isolation: &str,
    installed: Vec<String>,
) -> Json {
    Json::object(vec![
        ("version", Json::count(version)),
        ("plan", proposal.to_json()),
        (
            "child_environment",
            Json::object(vec![
                (
                    "inherits",
                    Json::Arr(
                        aporia_sandbox::minimal_environment()
                            .iter()
                            .map(Json::text)
                            .collect(),
                    ),
                ),
                (
                    "home",
                    Json::text(if private_home { "private" } else { "yours" }),
                ),
                ("isolation", Json::text(isolation)),
                (
                    "installed",
                    Json::Arr(installed.into_iter().map(Json::text).collect()),
                ),
            ]),
        ),
    ])
}

fn parse_scope(fields: &json::Fields) -> Result<ScopeRequest, ToolFailure> {
    let value = json::required(fields, "scope").map_err(ToolFailure::from)?;
    let scope = json::fields(value)
        .ok_or_else(|| ToolFailure::new(ErrorClass::InvalidArguments, "scope must be an object"))?;
    json::only(scope, &SCOPE_FIELDS).map_err(ToolFailure::from)?;
    let allow_exec = bounded(json::string_array(scope, "allow_exec")?, "allow_exec")?;
    for program in &allow_exec {
        validate_program(program).map_err(ToolFailure::from)?;
    }
    let allow_write = json::required(scope, "allow_write")
        .map_err(ToolFailure::from)?
        .as_bool()
        .ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::InvalidArguments,
                "field `allow_write` must be a boolean",
            )
        })?;
    // Optional, and false when absent: a plan that does not mention the network does not ask for it.
    let allow_network = match json::field(scope, "allow_network") {
        None => false,
        Some(value) => value.as_bool().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::InvalidArguments,
                "field `allow_network` must be a boolean",
            )
        })?,
    };
    // Optional: the hosts a plan needs, instead of the whole network. Checked as `--allow-host` is, so
    // a mistake is refused here, with the reason, where the model can correct it.
    let network_hosts = match json::field(scope, "network_hosts") {
        None => Vec::new(),
        Some(_) => bounded(json::string_array(scope, "network_hosts")?, "network_hosts")?,
    };
    let network_hosts = crate::scope::expand_hosts(&network_hosts, allow_network)
        .map_err(|reason| ToolFailure::new(ErrorClass::InvalidArguments, reason))?;
    Ok(ScopeRequest {
        allow_exec,
        allow_write,
        allow_network,
        network_hosts,
        max_turns: json::u64_value(scope, "max_turns").map_err(ToolFailure::from)?,
        max_tool_calls: json::u64_value(scope, "max_tool_calls").map_err(ToolFailure::from)?,
        timeout_ms: json::u64_value(scope, "timeout_ms").map_err(ToolFailure::from)?,
    })
}

struct ProposePlan {
    meta: ToolMeta,
}

impl ProposePlan {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "propose_plan",
                "Propose the investigation plan: the objective, evidence-backed gaps, ordered tasks, and the scope it needs. The host validates every citation and permission before a person sees it.",
                PLAN_SCHEMA,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for ProposePlan {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "propose_plan needs an investigation session",
            )
        })?;
        let limits = session.limits();
        let private_home = session.private_home();
        let known = session.investigation().evidence_ids();
        let proposal = parse_proposal(arguments, &known, &limits)?;
        let version = session.investigation().revisions.len() as u64 + 1;
        session
            .investigation()
            .revisions
            .push(crate::investigation::PlanRevision {
                version,
                proposal: proposal.clone(),
                decision: None,
                scope: None,
            });
        session.journal(
            "plan.proposed",
            Json::object(vec![
                ("version", Json::count(version)),
                ("plan", proposal.to_json()),
            ]),
        )?;
        let request = ApprovalRequest {
            kind: ApprovalKind::Plan,
            title: format!("approve plan version {version}"),
            detail: approval_detail(
                version,
                &proposal,
                private_home,
                &session.isolation_summary(),
                session.installed(),
            ),
        };
        session.request_approval(request);
        Ok(ToolOutput::text(format!(
            "plan version {version} was recorded with {} gaps and {} tasks; it is waiting for approval",
            proposal.gaps.len(),
            proposal.tasks.len()
        )))
    }
}

struct RevisePlan {
    meta: ToolMeta,
}

impl RevisePlan {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "revise_plan",
                "Propose a new version of the plan. If it asks for more permission than the approved version, the person is asked again.",
                PLAN_SCHEMA,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for RevisePlan {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "revise_plan needs an investigation session",
            )
        })?;
        let limits = session.limits();
        let private_home = session.private_home();
        let (known, approved_scope) = {
            let investigation = session.investigation();
            (investigation.evidence_ids(), investigation.scope.clone())
        };
        let proposal = parse_proposal(arguments, &known, &limits)?;
        let kind = match &approved_scope {
            Some(scope) => {
                let asked = crate::scope::expansions(scope, &proposal.scope.as_scope());
                if asked.is_empty() {
                    ApprovalKind::Plan
                } else {
                    ApprovalKind::ScopeExpansion
                }
            }
            None => ApprovalKind::Plan,
        };
        let version = session.investigation().revisions.len() as u64 + 1;
        session
            .investigation()
            .revisions
            .push(crate::investigation::PlanRevision {
                version,
                proposal: proposal.clone(),
                decision: None,
                scope: None,
            });
        session.journal(
            "plan.proposed",
            Json::object(vec![
                ("version", Json::count(version)),
                ("plan", proposal.to_json()),
            ]),
        )?;
        let title = match kind {
            ApprovalKind::ScopeExpansion => {
                format!("approve plan version {version}, which asks for more permission")
            }
            _ => format!("approve plan version {version}"),
        };
        session.request_approval(ApprovalRequest {
            kind,
            title,
            detail: approval_detail(
                version,
                &proposal,
                private_home,
                &session.isolation_summary(),
                session.installed(),
            ),
        });
        Ok(ToolOutput::text(format!(
            "plan version {version} was recorded; it is waiting for approval"
        )))
    }
}

struct RecordFinding {
    meta: ToolMeta,
}

impl RecordFinding {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "record_finding",
                "Record one grounded statement. The evidence must be ids this investigation recorded (F for facts, I for tool invocations, E for experiment outcomes).",
                r#"{"type":"object","properties":{"kind":{"type":"string","enum":["observation","interpretation","hypothesis"]},"severity":{"type":"string","enum":["critical","high","moderate","info"]},"text":{"type":"string"},"evidence":{"type":"array","items":{"type":"string"}},"uncertainty":{"type":"string"}},"required":["kind","severity","text","evidence","uncertainty"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for RecordFinding {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "record_finding needs an investigation session",
            )
        })?;
        let known: BTreeSet<String> = session
            .investigation()
            .evidence_ids()
            .into_iter()
            .map(str::to_string)
            .collect();
        let mut finding: Finding = parse_finding(arguments, &known)
            .map_err(|reason| ToolFailure::new(ErrorClass::InvalidArguments, reason))?;
        // Compare the finding's quantities with the evidence it cites. Skipped when any cited item's
        // full text is not held, because absence cannot be shown from a truncation.
        let investigation = session.investigation();
        let cited: Option<Vec<&str>> = finding
            .evidence
            .iter()
            .map(|id| investigation.full_text(id))
            .collect();
        if let Some(cited) = cited {
            finding.unverified = crate::grounding::unsupported(
                &finding.text,
                &cited,
                &[investigation.objective.as_str()],
            );
        }
        finding.own_change =
            investigation.only_own_changes(finding.evidence.iter().map(String::as_str));
        let own_change = finding.own_change.then(|| finding.evidence.join(", "));
        let number = investigation.findings.len() + 1;
        // Said once for each quantity. Asking again makes a diligent model record the finding again, which is
        // flagged again (run 22 did it five times); the flag itself is on every finding that earns it.
        let unverified: Vec<String> = finding
            .unverified
            .iter()
            .filter(|quantity| {
                !investigation
                    .findings
                    .iter()
                    .any(|earlier| earlier.unverified.contains(quantity))
            })
            .cloned()
            .collect();
        session.journal("finding.recorded", finding.to_json())?;
        session.investigation().findings.push(finding);
        let mut message = format!("finding {number} was recorded");
        if !unverified.is_empty() {
            let _ = write!(
                message,
                ", but these quantities appear in none of the evidence it cites: {}. The finding stands and the report marks them. If a number came from somewhere else, cite that next time; if you derived it, nothing more is needed. Go on with the work.",
                unverified.join(", ")
            );
        }
        if let Some(cited) = own_change {
            let _ = write!(
                message,
                ". It cites only what you wrote yourself ({cited}), which shows what a file says and not what the program does, and the report marks it so. If it states a result, run the program and record what it printed."
            );
        }
        Ok(ToolOutput::text(message))
    }
}

struct ProposeExperiment {
    meta: ToolMeta,
}

impl ProposeExperiment {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "propose_experiment",
                "Add an item to the improvement backlog: the question, why it matters, the method, the variables, the data it needs, what would count as success, and the risk. Without a runner it stays a proposal, never a completed experiment.",
                r#"{"type":"object","properties":{"title":{"type":"string"},"question":{"type":"string"},"reason":{"type":"string"},"evidence":{"type":"array","items":{"type":"string"}},"priority":{"type":"string","enum":["critical","high","recommended","exploratory"]},"methodology":{"type":"string"},"variables":{"type":"array","items":{"type":"string"}},"dependencies":{"type":"array","items":{"type":"string"}},"required_data":{"type":"array","items":{"type":"string"}},"expected_outcomes":{"type":"string"},"metrics":{"type":"array","items":{"type":"string"}},"estimated_cost":{"type":"string"},"success_criteria":{"type":"string"},"risks":{"type":"string"}},"required":["title","question","reason","evidence","priority","methodology","variables","dependencies","required_data","expected_outcomes","metrics","estimated_cost","success_criteria","risks"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for ProposeExperiment {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "propose_experiment needs an investigation session",
            )
        })?;
        let fields = json::fields(arguments).ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::InvalidArguments,
                "an experiment must be an object",
            )
        })?;
        let known = session.investigation().evidence_ids();
        let evidence = list(fields, "evidence")?;
        for reference in &evidence {
            if !known.contains(reference.as_str()) {
                return Err(ToolFailure::new(
                    ErrorClass::InvalidArguments,
                    format!("`{reference}` is not evidence this investigation recorded"),
                ));
            }
        }
        let experiment = Experiment {
            id: session.investigation().next_experiment_id(),
            title: text(fields, "title")?,
            question: text(fields, "question")?,
            reason: text(fields, "reason")?,
            evidence,
            priority: text(fields, "priority")?,
            methodology: text(fields, "methodology")?,
            variables: list(fields, "variables")?,
            dependencies: list(fields, "dependencies")?,
            required_data: list(fields, "required_data")?,
            expected_outcomes: text(fields, "expected_outcomes")?,
            metrics: list(fields, "metrics")?,
            estimated_cost: text(fields, "estimated_cost")?,
            success_criteria: text(fields, "success_criteria")?,
            risks: text(fields, "risks")?,
            status: ExperimentStatus::Proposed,
            result: None,
            follow_up: None,
        };
        let id = experiment.id.clone();
        session
            .journal("experiment.changed", experiment.to_json())
            .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))?;
        session.investigation().upsert_experiment(experiment);
        Ok(ToolOutput::text(format!(
            "experiment {id} was added to the backlog as a proposal"
        )))
    }
}

struct UpdateExperiment {
    meta: ToolMeta,
}

impl UpdateExperiment {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "update_experiment",
                "Update a backlog item: its status, its result, what it should follow up with, or its priority. A failed experiment stays in the history.",
                r#"{"type":"object","properties":{"id":{"type":"string"},"status":{"type":"string","enum":["proposed","approved","ready","running","completed","failed","inconclusive","blocked","cancelled"]},"result":{"type":"string"},"follow_up":{"type":"string"},"priority":{"type":"string","enum":["critical","high","recommended","exploratory"]}},"required":["id"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for UpdateExperiment {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "update_experiment needs an investigation session",
            )
        })?;
        let fields = json::fields(arguments).ok_or_else(|| {
            ToolFailure::new(ErrorClass::InvalidArguments, "an update must be an object")
        })?;
        let id = text(fields, "id")?;
        let status = match json::optional_string(fields, "status")? {
            Some(text) => Some(ExperimentStatus::parse(text).map_err(ToolFailure::from)?),
            None => None,
        };
        let priority = match json::optional_string(fields, "priority")? {
            Some(text) => {
                if Priority::parse(text).is_none() {
                    return Err(ToolFailure::new(
                        ErrorClass::InvalidArguments,
                        format!("`{text}` is not one of critical, high, recommended, exploratory"),
                    ));
                }
                Some(text.to_string())
            }
            None => None,
        };
        let result = json::optional_string(fields, "result")?.map(str::to_string);
        let follow_up = json::optional_string(fields, "follow_up")?.map(str::to_string);

        let existing = session
            .investigation()
            .experiment(&id)
            .cloned()
            .ok_or_else(|| {
                ToolFailure::new(
                    ErrorClass::NotFound,
                    format!("there is no experiment `{id}` in the backlog"),
                )
            })?;
        let mut updated = existing;
        if let Some(status) = status {
            updated.status = status;
        }
        if let Some(priority) = priority {
            updated.priority = priority;
        }
        if let Some(result) = result {
            updated.result = Some(result);
        }
        if let Some(follow_up) = follow_up {
            updated.follow_up = Some(follow_up);
        }
        // A finished experiment is a claim about what happened, so it must point at something
        // that happened: a result citing recorded evidence. Completing a run is not a result.
        if matches!(
            updated.status,
            ExperimentStatus::Completed | ExperimentStatus::Failed | ExperimentStatus::Inconclusive
        ) {
            let known = session.investigation().evidence_ids();
            let cited: Vec<&str> = updated
                .result
                .as_deref()
                .unwrap_or("")
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|token| known.contains(token))
                .collect();
            let investigation = session.investigation();
            if cited.is_empty() || investigation.only_own_changes(cited.iter().copied()) {
                let mut reason = cite_in_result(&investigation.evidence);
                if !cited.is_empty() {
                    reason = format!(
                        "{} is where you wrote something, which does not show what happens when it runs; {reason}",
                        cited.join(", ")
                    );
                }
                return Err(ToolFailure::new(ErrorClass::InvalidArguments, reason));
            }
        }
        session
            .journal("experiment.changed", updated.to_json())
            .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))?;
        session.investigation().upsert_experiment(updated);
        // Report the state that was stored, not the state that was asked for: the upsert keeps
        // a finished experiment's outcome, and the model must hear what the record now says.
        let stored = session
            .investigation()
            .experiment(&id)
            .expect("the item was just upserted");
        Ok(ToolOutput::text(format!(
            "experiment {id} is now {}",
            stored.status.as_str()
        )))
    }
}

/// What a result without a citation is told: where the id goes, and the runs it could mean. Run 24 (#87) had
/// a true result and sent it six times, because the refusal named the rule and not the place.
fn cite_in_result(evidence: &[crate::investigation::Evidence]) -> String {
    let runs: Vec<String> = evidence
        .iter()
        .rev()
        .filter(|item| {
            [
                "run_command:",
                "instrument_run:",
                "prove_model:",
                "check_proof:",
            ]
            .iter()
            .any(|tool| item.detail.starts_with(tool))
        })
        .take(3)
        .map(|item| {
            let what: String = item
                .detail
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(80)
                .collect();
            format!("{} ({what})", item.id)
        })
        .collect();
    let mut text = "a finished experiment needs evidence: write the id of what shows it inside the `result` text itself, for example \"... [I7]\"".to_string();
    if runs.is_empty() {
        text.push_str(". No program has been run yet, so there is no run to cite; run it first, or cite the file read that settles it");
    } else {
        let _ = write!(text, ". The last programs run: {}", runs.join("; "));
    }
    text
}

struct UpdateTask {
    meta: ToolMeta,
}

impl UpdateTask {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "update_task",
                "Mark a planned task as running, completed, failed or skipped. The task must be one the approved plan defines.",
                r#"{"type":"object","properties":{"id":{"type":"string"},"status":{"type":"string","enum":["pending","running","completed","failed","skipped"]}},"required":["id","status"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for UpdateTask {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "update_task needs an investigation session",
            )
        })?;
        let fields = json::fields(arguments).ok_or_else(|| {
            ToolFailure::new(ErrorClass::InvalidArguments, "an update must be an object")
        })?;
        let id = text(fields, "id")?;
        let status =
            TaskStatus::parse(json::string(fields, "status")?).map_err(ToolFailure::from)?;
        let revision = session.investigation().approved_revision().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Denied,
                "no plan is approved, so there are no planned tasks to update",
            )
        })?;
        let task = revision
            .proposal
            .tasks
            .iter()
            .find(|task| task.id == id)
            .cloned()
            .ok_or_else(|| {
                ToolFailure::new(
                    ErrorClass::NotFound,
                    format!("the approved plan has no task `{id}`"),
                )
            })?;
        let mut updated = task.clone();
        updated.status = status;
        session
            .journal("task.changed", updated.to_json())
            .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))?;
        // The task lives in the approved revision, so the change is written back there.
        let approved_version = session.investigation().approved_version.unwrap_or(0);
        if let Some(revision) = session
            .investigation()
            .revisions
            .iter_mut()
            .find(|revision| revision.version == approved_version)
            && let Some(slot) = revision
                .proposal
                .tasks
                .iter_mut()
                .find(|task| task.id == id)
        {
            slot.status = status;
        }
        Ok(ToolOutput::text(format!(
            "task {id} is now {}",
            status.as_str()
        )))
    }
}

struct Finish {
    meta: ToolMeta,
}

impl Finish {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "finish",
                "Close the investigation with a summary, the next steps, and an explicit list of what is still unresolved. Use it only when the work is done or when nothing more is warranted. If the workspace was changed, run what shows the change works first: closing over a change that failed or was never run is refused until it is corrected, reverted or admitted in `unresolved`.",
                r#"{"type":"object","properties":{"summary":{"type":"string"},"next_steps":{"type":"array","items":{"type":"string"}},"unresolved":{"type":"array","items":{"type":"string"}}},"required":["summary","next_steps","unresolved"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for Finish {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "finish needs an investigation session",
            )
        })?;
        let fields = json::fields(arguments).ok_or_else(|| {
            ToolFailure::new(ErrorClass::InvalidArguments, "finish takes one object")
        })?;
        json::only(fields, &["summary", "next_steps", "unresolved"]).map_err(ToolFailure::from)?;
        let summary = text(fields, "summary")?;
        let next_steps = list(fields, "next_steps")?;
        let unresolved = list(fields, "unresolved")?;
        // A closing summary is held to what the host saw after the last change (see `crate::check`).
        // What the session allows counts, and not only what the plan asked for: a program the plan forgot can
        // still be asked for, and a change nobody ran is not excused by the plan's not planning to.
        let session_can_run = !session.limits().allow_exec.is_empty();
        let investigation = session.investigation();
        let can_run = investigation
            .scope
            .as_ref()
            .is_some_and(|scope| session_can_run || !scope.allow_exec.is_empty());
        let refusal =
            investigation
                .ledger
                .close_refusal(&investigation.changes, can_run, &unresolved);
        // A refusal nobody can answer would only lose the summary. The verdict is in the report either way.
        if let Some(refusal) = refusal
            && session.can_answer()
        {
            return Err(ToolFailure::new(ErrorClass::Unsupported, refusal));
        }
        let delivery = crate::orchestrator::Delivery {
            summary,
            next_steps,
            unresolved,
        };
        session
            .journal("delivery", delivery.to_json())
            .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))?;
        session.deliver(delivery);
        Ok(ToolOutput::text("the investigation is closed"))
    }
}

/// The scope a plan would be judged against, exposed for the engine's own checks.
#[must_use]
pub fn requested_scope(proposal: &Proposal) -> Scope {
    proposal.scope.as_scope()
}

#[cfg(test)]
mod schema_tests {
    use super::*;
    use crate::tools::schema::validate;

    fn keys(value: &Json) -> Vec<String> {
        let mut keys: Vec<String> =
            json::field(json::fields(value).expect("an object"), "properties")
                .and_then(json::fields)
                .expect("properties")
                .iter()
                .map(|(key, _)| key.clone())
                .collect();
        keys.sort();
        keys
    }

    fn sorted(names: &[&str]) -> Vec<String> {
        let mut names: Vec<String> = names.iter().map(|name| (*name).to_string()).collect();
        names.sort();
        names
    }

    fn property<'a>(schema: &'a Json, name: &str) -> &'a Json {
        json::field(
            json::fields(
                json::field(json::fields(schema).expect("object"), "properties")
                    .expect("properties"),
            )
            .expect("properties are an object"),
            name,
        )
        .unwrap_or_else(|| panic!("no property {name}"))
    }

    #[test]
    fn the_plan_schema_names_exactly_the_fields_the_parsers_accept() {
        let schema = Json::parse(PLAN_SCHEMA).expect("valid JSON");
        assert_eq!(keys(&schema), sorted(&PLAN_FIELDS));
        let gap = json::field(json::fields(property(&schema, "gaps")).unwrap(), "items").unwrap();
        assert_eq!(keys(gap), sorted(&GAP_FIELDS));
        let task = json::field(json::fields(property(&schema, "tasks")).unwrap(), "items").unwrap();
        assert_eq!(keys(task), sorted(&TASK_FIELDS));
        assert_eq!(keys(property(&schema, "scope")), sorted(&SCOPE_FIELDS));
        // Everything required is a property, and the optional scope fields are the network ones only.
        let required = |node: &Json| -> Vec<String> {
            json::string_array(json::fields(node).unwrap(), "required").unwrap()
        };
        for (node, all) in [
            (&schema, &PLAN_FIELDS[..]),
            (gap, &GAP_FIELDS[..]),
            (task, &TASK_FIELDS[..]),
        ] {
            assert_eq!(
                sorted(all),
                {
                    let mut required = required(node);
                    required.sort();
                    required
                },
                "every field of the plan, a gap and a task is required"
            );
        }
        let scope_required = required(property(&schema, "scope"));
        for optional in ["allow_network", "network_hosts"] {
            assert!(
                !scope_required.contains(&optional.to_string()),
                "{optional}"
            );
        }
        assert_eq!(scope_required.len(), SCOPE_FIELDS.len() - 2);
    }

    #[test]
    fn every_list_in_a_plan_is_bounded_by_the_parsers_now_that_the_schema_does_not_bound_it() {
        let many = |n: usize| {
            let items: Vec<String> = (0..n).map(|_| "\"F1\"".to_string()).collect();
            format!("[{}]", items.join(","))
        };
        let plan = |gap_evidence: &str,
                    gap_ids: &str,
                    depends_on: &str,
                    allow_exec: &str,
                    hosts: &str| {
            format!(
                r#"{{"objective":"o","gaps":[{{"id":"G1","title":"t","priority":"high","why":"w","condition":"c","evidence":{gap_evidence}}}],"tasks":[{{"id":"T1","title":"t","question":"q","gap_ids":{gap_ids},"depends_on":{depends_on},"method":"m","expected_evidence":"e","success_criteria":"s","estimated_cost":"c","risk":"r"}}],"scope":{{"allow_exec":{allow_exec},"allow_write":false,"network_hosts":{hosts},"max_turns":8,"max_tool_calls":16,"timeout_ms":60000}},"success_criteria":"done"}}"#
            )
        };
        let known: BTreeSet<&str> = ["F1"].into_iter().collect();
        let limits = crate::scope::ScopeLimits {
            allow_exec: vec!["python3".to_string()],
            allow_write: true,
            allow_network: true,
            max_turns: 64,
            max_tool_calls: 64,
            timeout_ms: 600_000,
        };
        let parse = |text: String| parse_proposal(&Json::parse(&text).unwrap(), &known, &limits);
        let ok = plan(
            "[\"F1\"]",
            "[\"G1\"]",
            "[]",
            "[\"python3\"]",
            "[\"crates.io\"]",
        );
        assert!(parse(ok).is_ok(), "the baseline plan is valid");
        for (what, text) in [
            ("evidence", plan(&many(33), "[\"G1\"]", "[]", "[]", "[]")),
            ("gap_ids", plan("[\"F1\"]", &many(33), "[]", "[]", "[]")),
            (
                "depends_on",
                plan("[\"F1\"]", "[\"G1\"]", &many(33), "[]", "[]"),
            ),
            (
                "allow_exec",
                plan("[\"F1\"]", "[\"G1\"]", "[]", &many(33), "[]"),
            ),
            (
                "network_hosts",
                plan("[\"F1\"]", "[\"G1\"]", "[]", "[]", &many(33)),
            ),
        ] {
            let error = parse(text).unwrap_err();
            assert!(
                error
                    .message
                    .contains(&format!("`{what}` has more than 32 items")),
                "{what}: {}",
                error.message
            );
        }
    }

    #[test]
    fn the_plan_schema_has_no_bound_that_a_grammar_compiler_expands_into_nested_repetition() {
        // llama.cpp turns `maxLength: n` into n nested optional characters and refuses past 256 levels,
        // and the server then aborts. The parsers enforce the lengths and counts; the schema must not.
        for keyword in ["maxLength", "maxItems"] {
            assert!(
                !PLAN_SCHEMA.contains(keyword),
                "{keyword} in the plan schema"
            );
        }
    }

    #[test]
    fn a_plan_the_parsers_accept_passes_the_schema_and_a_guess_at_a_field_name_is_refused_with_the_list()
     {
        let schema = Json::parse(PLAN_SCHEMA).unwrap();
        let plan = r#"{"objective":"find why","gaps":[{"id":"G1","title":"t","priority":"high","why":"w","condition":"c","evidence":["F1"]}],"tasks":[{"id":"T1","title":"t","question":"q","gap_ids":["G1"],"depends_on":[],"method":"m","expected_evidence":"e","success_criteria":"s","estimated_cost":"c","risk":"r"}],"scope":{"allow_exec":["python3"],"allow_write":true,"network_hosts":["crates.io"],"max_turns":8,"max_tool_calls":16,"timeout_ms":60000},"success_criteria":"done"}"#;
        validate(&schema, &Json::parse(plan).unwrap(), "plan").expect("a complete plan is valid");
        // What two different models wrote for a gap.
        let guessed = plan.replace(r#""why":"w","condition":"c""#, r#""description":"w""#);
        let error = validate(&schema, &Json::parse(&guessed).unwrap(), "plan").unwrap_err();
        assert!(error.contains("unknown field `description`"), "{error}");
        assert!(
            error.contains("id, title, priority, why, condition, evidence"),
            "{error}"
        );
        // A priority outside the four.
        let bad = plan.replace(r#""priority":"high""#, r#""priority":"urgent""#);
        assert!(validate(&schema, &Json::parse(&bad).unwrap(), "plan").is_err());
        // The plan tools carry this schema, not a looser one.
        for tool in [ProposePlan::new().meta, RevisePlan::new().meta] {
            assert_eq!(tool.parameters, schema, "{}", tool.name);
        }
    }
}
