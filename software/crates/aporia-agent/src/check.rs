//! What has been run since the last change, and what it said: the host's own account of a change.
//!
//! A model's closing words are not evidence. The first live run that changed a project (#87, run 15)
//! broke an import, was shown the `ImportError`, and closed with "the experiment output confirms proper
//! convergence". Every fact needed to contradict that was already in the journal, and nothing compared
//! them. This module does: it follows the changes and the programs run after them, in order, and says one
//! of four things. The report prints it before the model's summary, and `finish` is held to it.
//!
//! What it does **not** say is that a change is correct. A program that exits 0 may test nothing, and a
//! command may itself alter files. "Ran clean" is a statement about exit statuses after the last recorded
//! change, and is worded as one.
//!
//! The ledger is rebuilt from the journal on a resume by the same two calls the engine makes, so both
//! reach the same verdict.

use crate::investigation::FileChange;
use crate::json;
use crate::provider::ToolCall;
use aporia_store::Json;

/// The most of a failure's own words the verdict repeats.
const SAID: usize = 240;

/// One program run after the last change, with its latest outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The evidence id of the run.
    pub invocation: String,
    /// The command as it was asked for, with its directory when it had one.
    pub command: String,
    pub ok: bool,
    /// The line of the failure that says the most; empty for a run that succeeded.
    pub said: String,
}

/// What the engine keeps as it goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    runs: Vec<Run>,
    /// Whether `finish` was already refused since the last change or run.
    close_refused: bool,
}

/// The verdict on the workspace's changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeCheck {
    /// Nothing was changed, or every change was put back.
    Unchanged,
    /// Something was changed and no program has been run since.
    NotRun,
    /// At least one program's latest run since the last change failed.
    Failing(Vec<Run>),
    /// Every program run since the last change exited 0 the last time it ran.
    RanClean(Vec<Run>),
}

impl Ledger {
    /// A file changed: whatever ran before says nothing about the workspace as it now is.
    pub fn changed(&mut self) {
        *self = Self::default();
    }

    /// A tool call completed. Only a program that actually ran counts: a call that was denied or
    /// malformed is not an observation of the change.
    pub fn completed(
        &mut self,
        invocation: &str,
        call: &ToolCall,
        class: Option<&str>,
        text: &str,
    ) {
        if call.name == "finish" {
            // Only this ledger's own refusal counts: a malformed `finish` was never told what is wrong.
            self.close_refused |= class == Some("unsupported");
            return;
        }
        // A program that ran and did not write what it was to write is `not_found`, like a missing directory
        // it never ran in; only the first is an observation (seen in run 17).
        let ran = matches!(class, None | Some("execution" | "timeout"))
            || (class == Some("not_found") && text.contains(crate::tools::command::NOT_PRODUCED));
        let Some(command) = program_run(call).filter(|_| ran) else {
            return;
        };
        self.close_refused = false;
        self.runs.retain(|run| run.command != command);
        self.runs.push(Run {
            invocation: invocation.to_string(),
            command,
            ok: class.is_none(),
            said: if class.is_none() {
                String::new()
            } else {
                telling_line(text)
            },
        });
    }

    /// The verdict, given every change recorded so far.
    #[must_use]
    pub fn check(&self, changes: &[FileChange]) -> ChangeCheck {
        if net_unchanged(changes) {
            return ChangeCheck::Unchanged;
        }
        if self.runs.is_empty() {
            return ChangeCheck::NotRun;
        }
        let failing: Vec<Run> = self.runs.iter().filter(|run| !run.ok).cloned().collect();
        if failing.is_empty() {
            ChangeCheck::RanClean(self.runs.clone())
        } else {
            ChangeCheck::Failing(failing)
        }
    }

    /// Why the investigation may not be closed yet, or `None` when it may.
    ///
    /// The first `finish` over a change that failed, or was never run, is refused and told which. After
    /// that the model may close, but only by saying in `unresolved` that something is: an honest "I could
    /// not fix it" is a result, and must stay possible, while a silent one is not. `can_run` is whether
    /// this session may run anything at all; when it may not, an unrun change is not the model's doing.
    #[must_use]
    pub fn close_refusal(
        &self,
        changes: &[FileChange],
        can_run: bool,
        unresolved: &[String],
    ) -> Option<String> {
        let problem = match self.check(changes) {
            ChangeCheck::Unchanged | ChangeCheck::RanClean(_) => return None,
            ChangeCheck::NotRun if !can_run => return None,
            ChangeCheck::NotRun => {
                "the workspace was changed and nothing has been run since, so nothing shows the change works"
                    .to_string()
            }
            ChangeCheck::Failing(runs) => format!(
                "the workspace was changed and what was run since is failing: {}",
                describe_runs(&runs)
            ),
        };
        if self.close_refused && !unresolved.is_empty() {
            return None;
        }
        Some(format!(
            "the investigation is not closed: {problem}. Correct the change and run it again, put the file back \
             with `revert_file`, or, if it cannot be made to work, call `finish` again and say so in `unresolved`"
        ))
    }
}

/// The verdict a journal's events give, whoever wrote them: a record made before this check existed is
/// judged by the same rule as a new one. The caller has verified the chain.
///
/// # Errors
/// A line that is not an event, or an event without the fields its kind has.
pub fn from_journal(text: &str) -> Result<ChangeCheck, String> {
    let mut ledger = Ledger::default();
    let mut changes: Vec<FileChange> = Vec::new();
    let mut requested: std::collections::BTreeMap<String, ToolCall> =
        std::collections::BTreeMap::new();
    for line in text.lines().filter(|line| !line.is_empty()) {
        let event = Json::parse(line).map_err(|error| error.to_string())?;
        let fields = json::fields(&event).ok_or("a journal line is not an object")?;
        let payload = json::required(fields, "payload")?;
        let kind = json::string(fields, "kind")?;
        if kind == "change.applied" {
            let change = FileChange::from_json(payload)?;
            if change.before != change.after {
                ledger.changed();
            }
            changes.push(change);
            continue;
        }
        if kind != "tool.requested" && kind != "tool.completed" {
            continue;
        }
        let payload = json::fields(payload).ok_or("a tool event has no payload object")?;
        let id = json::string(payload, "call")?;
        if kind == "tool.requested" {
            requested.insert(
                id.to_string(),
                ToolCall {
                    id: id.to_string(),
                    name: json::string(payload, "name")?.to_string(),
                    arguments: json::string(payload, "arguments")?.to_string(),
                },
            );
        } else if let Some(call) = requested.get(id) {
            let ok = json::field(payload, "ok").and_then(Json::as_bool) == Some(true);
            let class = json::optional_string(payload, "class")?.or(Some("internal"));
            ledger.completed(
                json::string(payload, "invocation")?,
                call,
                if ok { None } else { class },
                json::string(payload, "text")?,
            );
        }
    }
    Ok(ledger.check(&changes))
}

impl ChangeCheck {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unchanged => "unchanged",
            Self::NotRun => "not_run",
            Self::Failing(_) => "failing",
            Self::RanClean(_) => "ran_clean",
        }
    }

    /// One sentence for a person, saying no more than the exit statuses do.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Self::Unchanged => "the workspace holds no net change".to_string(),
            Self::NotRun => {
                "NOT RUN: nothing was run after the last change, so nothing here shows it works"
                    .to_string()
            }
            Self::Failing(runs) => format!(
                "FAILING: what was run after the last change ended in failure: {}",
                describe_runs(runs)
            ),
            Self::RanClean(runs) => format!(
                "every program run after the last change exited 0 the last time it ran: {} (an exit status, not a proof that the change is right)",
                describe_runs(runs)
            ),
        }
    }

    #[must_use]
    pub fn to_json(&self) -> Json {
        let runs = match self {
            Self::Failing(runs) | Self::RanClean(runs) => runs.as_slice(),
            Self::Unchanged | Self::NotRun => &[],
        };
        Json::object(vec![
            ("state", Json::text(self.as_str())),
            (
                "runs",
                Json::Arr(
                    runs.iter()
                        .map(|run| {
                            Json::object(vec![
                                ("invocation", Json::text(&run.invocation)),
                                ("command", Json::text(&run.command)),
                                ("ok", Json::Bool(run.ok)),
                                ("said", Json::text(&run.said)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

fn describe_runs(runs: &[Run]) -> String {
    runs.iter()
        .map(|run| {
            let said = if run.said.is_empty() {
                String::new()
            } else {
                format!(": {}", run.said)
            };
            format!("`{}` [{}]{said}", run.command, run.invocation)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Whether every path ended with the bytes it started with.
fn net_unchanged(changes: &[FileChange]) -> bool {
    changes.iter().enumerate().all(|(index, change)| {
        // Judged once per path, at its first change.
        if changes[..index]
            .iter()
            .any(|earlier| earlier.path == change.path)
        {
            return true;
        }
        let last = changes.iter().rfind(|later| later.path == change.path);
        last.is_some_and(|last| last.after == change.before)
    })
}

/// The command a call ran, if it is a call that runs a program.
fn program_run(call: &ToolCall) -> Option<String> {
    let arguments = Json::parse(&call.arguments).ok()?;
    let fields = json::fields(&arguments)?;
    match call.name.as_str() {
        "run_command" => {
            let argv = json::string_array(fields, "argv").ok()?.join(" ");
            Some(match json::optional_string(fields, "cwd").ok().flatten() {
                Some(cwd) if cwd != "." && !cwd.is_empty() => format!("{argv} (in {cwd})"),
                _ => argv,
            })
        }
        "instrument_run" => Some(format!("instrument_run {}", arguments.to_compact())),
        _ => None,
    }
}

/// The one line of a failure worth repeating. A compiler puts it first (`error...`), an interpreter's
/// traceback puts it last.
fn telling_line(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('['))
        .collect();
    // The first line is the host's own ("`x` exited 1: ..."), so what follows it is looked at first.
    let body = lines.get(1..).unwrap_or_default();
    let line = body
        .iter()
        .find(|line| line.starts_with("error"))
        .or_else(|| body.last())
        .or_else(|| lines.first())
        .copied()
        .unwrap_or_default();
    if line.chars().count() <= SAID {
        line.to_string()
    } else {
        format!("{}...", line.chars().take(SAID).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::investigation::ChangeKind;

    fn change(path: &str, before: Option<&str>, after: Option<&str>) -> FileChange {
        FileChange {
            path: path.to_string(),
            kind: ChangeKind::Modified,
            before: before.map(str::to_string),
            after: after.map(str::to_string),
        }
    }

    fn call(name: &str, arguments: &str) -> ToolCall {
        ToolCall {
            id: "c".to_string(),
            name: name.to_string(),
            arguments: arguments.to_string(),
        }
    }

    fn run(program: &str) -> ToolCall {
        call(
            "run_command",
            &format!(r#"{{"argv":["python3","{program}"]}}"#),
        )
    }

    const TRACEBACK: &str = "error[execution]: `python3 experiment.py` exited 1: Traceback (most recent call last):\n  File \"experiment.py\", line 15, in <module>\n    from rule import exact_integral\nImportError: cannot import name 'exact_integral' from 'rule'";

    #[test]
    fn the_verdict_follows_what_ran_after_the_last_change() {
        let changes = [change("rule.py", Some("a"), Some("b"))];
        let mut ledger = Ledger::default();
        ledger.completed("I1", &run("experiment.py"), None, "exited 0");
        ledger.changed();
        assert_eq!(
            ledger.check(&changes),
            ChangeCheck::NotRun,
            "a run before the change says nothing"
        );
        ledger.completed("I2", &run("experiment.py"), Some("execution"), TRACEBACK);
        let ChangeCheck::Failing(runs) = ledger.check(&changes) else {
            panic!("{:?}", ledger.check(&changes));
        };
        assert_eq!(
            runs[0].said,
            "ImportError: cannot import name 'exact_integral' from 'rule'"
        );
        // Another program passing does not hide it; the same one passing does replace it.
        ledger.completed("I3", &run("other.py"), None, "exited 0");
        assert_eq!(ledger.check(&changes).as_str(), "failing");
        ledger.completed("I4", &run("experiment.py"), None, "exited 0");
        assert_eq!(ledger.check(&changes).as_str(), "ran_clean");
        // And a later change starts again.
        ledger.changed();
        assert_eq!(ledger.check(&changes), ChangeCheck::NotRun);
    }

    #[test]
    fn a_call_that_ran_nothing_is_not_an_observation() {
        let changes = [change("rule.py", Some("a"), Some("b"))];
        let mut ledger = Ledger::default();
        for class in ["denied", "invalid_arguments", "not_found"] {
            ledger.completed("I1", &run("experiment.py"), Some(class), "error");
        }
        ledger.completed(
            "I2",
            &call("read_file", r#"{"path":"rule.py"}"#),
            None,
            "text",
        );
        assert_eq!(ledger.check(&changes), ChangeCheck::NotRun);
    }

    #[test]
    fn a_change_that_was_put_back_needs_nothing_run() {
        let ledger = Ledger::default();
        assert_eq!(ledger.check(&[]), ChangeCheck::Unchanged);
        let back = [
            change("rule.py", Some("a"), Some("b")),
            change("rule.py", Some("b"), Some("a")),
        ];
        assert_eq!(ledger.check(&back), ChangeCheck::Unchanged);
        let created_and_removed = [
            change("new.py", None, Some("x")),
            change("new.py", Some("x"), None),
        ];
        assert_eq!(ledger.check(&created_and_removed), ChangeCheck::Unchanged);
        let one_left = [
            back[0].clone(),
            back[1].clone(),
            change("b.py", Some("p"), Some("q")),
        ];
        assert_eq!(ledger.check(&one_left), ChangeCheck::NotRun);
    }

    #[test]
    fn closing_over_a_failure_is_refused_once_and_then_only_allowed_when_it_is_admitted() {
        let changes = [change("rule.py", Some("a"), Some("b"))];
        let admitted = ["the fix breaks the import".to_string()];
        let mut ledger = Ledger::default();
        ledger.completed("I2", &run("experiment.py"), Some("execution"), TRACEBACK);
        // Refused the first time whatever `unresolved` says: it may be about something else.
        let refusal = ledger
            .close_refusal(&changes, true, &admitted)
            .expect("refused");
        assert!(
            refusal.contains("ImportError") && refusal.contains("[I2]"),
            "{refusal}"
        );
        ledger.completed("I3", &call("finish", "{}"), Some("unsupported"), "error");
        assert!(
            ledger.close_refusal(&changes, true, &[]).is_some(),
            "silence is not an admission"
        );
        assert_eq!(ledger.close_refusal(&changes, true, &admitted), None);
        // Running it again is new information, and the question is asked afresh.
        ledger.completed("I4", &run("experiment.py"), Some("execution"), TRACEBACK);
        assert!(ledger.close_refusal(&changes, true, &admitted).is_some());
        ledger.completed("I5", &run("experiment.py"), None, "exited 0");
        assert_eq!(ledger.close_refusal(&changes, true, &[]), None);
    }

    #[test]
    fn a_session_that_may_run_nothing_can_still_close() {
        let changes = [change("notes.md", Some("a"), Some("b"))];
        assert_eq!(Ledger::default().close_refusal(&changes, false, &[]), None);
        assert!(
            Ledger::default()
                .close_refusal(&changes, true, &[])
                .is_some()
        );
    }

    #[test]
    fn a_compilers_first_error_is_the_line_that_is_kept() {
        let text = "error[execution]: `cargo test` exited 101: Compiling x\nwarning: unused\nerror[E0425]: cannot find value `m`\n  --> src/lib.rs:4:5\nerror: could not compile";
        assert_eq!(telling_line(text), "error[E0425]: cannot find value `m`");
        assert_eq!(telling_line("`x` did not finish"), "`x` did not finish");
        assert_eq!(telling_line(""), "");
    }
}
