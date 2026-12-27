//! What has been run since the last change, and what it said: the host's own account of a change.
//!
//! A model's closing words are not evidence. The first live run that changed a project (#87, run 15)
//! broke an import, was shown the `ImportError`, and closed with "the experiment output confirms proper
//! convergence". Every fact needed to contradict that was already in the journal, and nothing compared
//! them. This module does: it follows the changes and the programs run after them, in order, and says one
//! of five things. The report prints it before the model's summary, and `finish` is held to it.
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
use crate::testfile::{exercises, is_test_file};
use crate::text::one_line;
use crate::tools::compare::{MARK, differing, in_short};
use aporia_store::Json;

/// The most of a failure's own words the verdict repeats.
const SAID: usize = 240;

/// What a call ran: how it is shown, what it is compared by, and the words themselves.
struct Program {
    command: String,
    /// Two runs with the same key are the same check; the later one stands.
    key: String,
    argv: Vec<String>,
    /// Where it ran, relative to the workspace root; empty for the root.
    directory: String,
    environment: Vec<String>,
}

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
    /// What the same command did with the original files, in a few words, when the host tried it.
    pub original: Option<String>,
    /// The lines of its output that differ from what it printed with them: `-` original, `+` now.
    pub altered: Vec<String>,
    key: String,
    argv: Vec<String>,
    directory: String,
    environment: Vec<String>,
    /// The agent's own script that it ran was deleted afterwards, so nobody can run it again.
    pub script_deleted: bool,
    /// It failed because it could not find a module, which its environment may be the reason for.
    lacked: bool,
}

/// What the engine keeps as it goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ledger {
    runs: Vec<Run>,
    /// Programs that never started, or were given a script that is not there: an observation only of a
    /// script the change removed.
    unstarted: Vec<Run>,
    /// The files that were run as programs, or as tests, at any time.
    scripts: std::collections::BTreeSet<String>,
    /// Whether `finish` was already refused since the last change or run.
    close_refused: bool,
    /// What functions did with many inputs since the last change: the function, the call, and what it said.
    tried: Vec<(String, String, String)>,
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
    /// What ran since the last change exited 0, and a test file that was changed was not among it.
    TestNotRun { tests: Vec<String>, runs: Vec<Run> },
    /// Every program run since the last change exited 0 the last time it ran.
    RanClean(Vec<Run>),
}

impl Run {
    /// Whether this failure was only the lack of what `later` adds to the environment (a `PYTHONPATH`, say):
    /// the same command in the same place, which could not find a module and then could.
    fn wanted_only(&self, later: &Program) -> bool {
        self.lacked
            && self.argv == later.argv
            && self.directory == later.directory
            && self
                .environment
                .iter()
                .all(|entry| later.environment.contains(entry))
    }
}

impl Ledger {
    /// A file changed: whatever ran before says nothing about the workspace as it now is.
    pub fn changed(&mut self) {
        *self = Self {
            scripts: std::mem::take(&mut self.scripts),
            ..Self::default()
        };
    }

    /// The agent deleted `path`, a file that it had made itself. Whether what ran before stands: it does when
    /// all of it succeeded and the file was only a script to run, which leaves the project as it was tested
    /// (#164). A failure is not kept by this, and not hidden either: the change is then one like any other.
    pub fn outlives_deletion(&mut self, path: &str) -> bool {
        let path = workspace_path(path);
        let stands = self.scripts.contains(&path)
            && !self.runs.is_empty()
            && self.unstarted.is_empty()
            && self.runs.iter().all(|run| run.ok);
        if stands {
            for run in &mut self.runs {
                run.script_deleted |= script(&run.argv, &run.directory).as_ref() == Some(&path);
            }
        }
        stands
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
        if call.name == crate::tools::inputs::NAME && class.is_none() {
            let key = text.split(": ").next().unwrap_or_default().to_string();
            self.tried.retain(|(function, ..)| *function != key);
            self.tried
                .push((key, invocation.to_string(), text.trim_end().to_string()));
            return;
        }
        // A program that ran and did not write what it was to write is `not_found`, like a missing directory
        // it never ran in; only the first is an observation (seen in run 17).
        let ran = matches!(class, None | Some("execution" | "timeout"))
            || (class == Some("not_found") && text.contains(crate::tools::command::NOT_PRODUCED));
        let Some(program) = program_run(call).filter(|_| ran) else {
            return;
        };
        let ok = class.is_none();
        let started = ok || !never_started(text, &program.argv);
        self.unstarted.retain(|run| run.key != program.key);
        let runs = if started {
            self.close_refused = false;
            self.scripts
                .extend(script(&program.argv, &program.directory));
            // The later run of the same check stands. One that did not start takes nothing back.
            self.runs
                .retain(|run| run.key != program.key && !(ok && run.wanted_only(&program)));
            &mut self.runs
        } else {
            &mut self.unstarted
        };
        runs.push(Run {
            invocation: invocation.to_string(),
            command: program.command,
            ok,
            said: if ok {
                String::new()
            } else if class == Some("timeout") {
                // Running out of time is the finding; the last thing it wrote is not.
                telling_line(text.lines().next().unwrap_or_default())
            } else {
                telling_line(text)
            },
            original: in_short(text),
            altered: differing(text),
            key: program.key,
            argv: program.argv,
            directory: program.directory,
            environment: program.environment,
            script_deleted: false,
            lacked: !ok
                && [
                    "ModuleNotFoundError",
                    "No module named",
                    "Cannot find module",
                ]
                .iter()
                .any(|words| text.contains(words)),
        });
    }

    /// What the changed functions do with many inputs, for a person: each result as the host wrote it, or, when
    /// Python files were changed and nobody looked, that nobody did. Empty when there is nothing to say.
    #[must_use]
    pub fn tried(&self, changes: &[FileChange]) -> String {
        let changed_python = net_changed(changes).iter().any(|change| {
            change.before.is_some()
                && !is_test_file(&change.path)
                && std::path::Path::new(&change.path)
                    .extension()
                    .is_some_and(|ending| ending == "py")
        });
        if self.tried.is_empty() {
            return if changed_python {
                "Nobody tried. Only the commands above were run; what the change does to other inputs is not known.\n"
                    .to_string()
            } else {
                String::new()
            };
        }
        let lines: Vec<String> = self
            .tried
            .iter()
            .flat_map(|(_, invocation, text)| {
                text.lines().enumerate().map(move |(at, line)| {
                    let start = if at == 0 {
                        format!("[{invocation}]")
                    } else {
                        " ".to_string()
                    };
                    format!("{start} {}\n", one_line(line))
                })
            })
            .collect();
        lines.concat()
    }

    /// The verdict, given every change recorded so far.
    #[must_use]
    pub fn check(&self, changes: &[FileChange]) -> ChangeCheck {
        let changed = net_changed(changes);
        if changed.is_empty() {
            return ChangeCheck::Unchanged;
        }
        // A script that cannot be found is a mistyped command, unless the change is what took it away.
        let took_away = |run: &&Run| {
            changed.iter().any(|change| {
                change.after.is_none()
                    && run.argv.iter().any(|word| {
                        workspace_path(&format!("{}/{word}", run.directory))
                            == workspace_path(&change.path)
                    })
            })
        };
        let failing: Vec<Run> = self
            .runs
            .iter()
            .filter(|run| !run.ok)
            .chain(self.unstarted.iter().filter(took_away))
            .cloned()
            .collect();
        if self.runs.is_empty() && failing.is_empty() {
            return ChangeCheck::NotRun;
        }
        if !failing.is_empty() {
            return ChangeCheck::Failing(failing);
        }
        let tests: Vec<String> = changed
            .into_iter()
            .filter(|change| change.after.is_some() && is_test_file(&change.path))
            .filter(|change| {
                !self
                    .runs
                    .iter()
                    .any(|run| exercises(&run.argv, &change.path))
            })
            .map(|change| change.path.clone())
            .collect();
        if tests.is_empty() {
            ChangeCheck::RanClean(self.runs.clone())
        } else {
            ChangeCheck::TestNotRun {
                tests,
                runs: self.runs.clone(),
            }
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
            ChangeCheck::TestNotRun { tests, .. } => format!(
                "{} was changed and never run, so nobody knows whether it passes; run it",
                quoted(&tests)
            ),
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
    Ok(replay(text)?.change_check())
}

/// [`crate::investigation::Investigation::verdict`] for a finished record: its journal and its workspace.
///
/// # Errors
/// As [`from_journal`].
pub fn verdict_of_record(text: &str, workspace: &std::path::Path) -> Result<String, String> {
    Ok(replay(text)?.verdict(workspace))
}

/// The part of an investigation that the verdict rests on, read back from its journal.
fn replay(text: &str) -> Result<crate::investigation::Investigation, String> {
    let mut seen = crate::investigation::Investigation::default();
    let mut requested: std::collections::BTreeMap<String, ToolCall> =
        std::collections::BTreeMap::new();
    for line in text.lines().filter(|line| !line.is_empty()) {
        let event = Json::parse(line).map_err(|error| error.to_string())?;
        let fields = json::fields(&event).ok_or("a journal line is not an object")?;
        let payload = json::required(fields, "payload")?;
        let kind = json::string(fields, "kind")?;
        if kind == "change.applied" {
            seen.apply_change(FileChange::from_json(payload)?);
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
            seen.completed(
                json::string(payload, "invocation")?,
                call,
                if ok { None } else { class },
                json::string(payload, "text")?,
            );
        }
    }
    Ok(seen)
}

impl ChangeCheck {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unchanged => "unchanged",
            Self::NotRun => "not_run",
            Self::Failing(_) => "failing",
            Self::TestNotRun { .. } => "test_not_run",
            Self::RanClean(_) => "ran_clean",
        }
    }

    /// One sentence for a person, saying no more than the exit statuses do. The commands and what they
    /// printed are somebody else's text, and a line break in one must not add a line to the host's words.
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
            Self::TestNotRun { tests, runs } => format!(
                "TEST NOT RUN: {} was changed and nothing run since names it, so it may not pass; what did run exited 0: {}",
                quoted(tests),
                describe_runs(runs)
            ),
            Self::RanClean(runs) => format!(
                "every program run after the last change exited 0 the last time it ran: {} (an exit status, not a proof that the change is right)",
                describe_runs(runs)
            ),
        }
    }

    fn runs(&self) -> &[Run] {
        match self {
            Self::Failing(runs) | Self::RanClean(runs) | Self::TestNotRun { runs, .. } => runs,
            Self::Unchanged | Self::NotRun => &[],
        }
    }

    /// What the change altered in the output of the commands that ran since, for a person to judge: an exit
    /// status cannot say that 0.99 became 1, and in run 38 neither did the report (#167). Empty when there is
    /// nothing to show, and otherwise a heading and the lines, each with a line break.
    #[must_use]
    pub fn altered(&self) -> String {
        const SHOWN: usize = 40;
        let mut lines: Vec<String> = Vec::new();
        for run in self.runs().iter().filter(|run| !run.altered.is_empty()) {
            lines.push(format!("[{}]", run.invocation));
            lines.extend(run.altered.iter().map(|line| one_line(line)));
        }
        if lines.is_empty() {
            return String::new();
        }
        let more = lines.len().saturating_sub(SHOWN);
        lines.truncate(SHOWN);
        if more > 0 {
            lines.push(format!("({more} more lines; the journal has them)"));
        }
        format!(
            "what the change altered in the output of these commands (`-` original files, `+` now):\n    {}\n",
            lines.join("\n    ")
        )
    }

    #[must_use]
    pub fn to_json(&self) -> Json {
        let runs = self.runs();
        let mut fields = vec![
            ("state", Json::text(self.as_str())),
            (
                "runs",
                Json::Arr(
                    runs.iter()
                        .map(|run| {
                            let mut fields = vec![
                                ("invocation", Json::text(&run.invocation)),
                                ("command", Json::text(&run.command)),
                                ("ok", Json::Bool(run.ok)),
                                ("said", Json::text(&run.said)),
                            ];
                            if let Some(original) = &run.original {
                                fields.push(("with_original_files", Json::text(original)));
                            }
                            if !run.altered.is_empty() {
                                let lines = run.altered.iter().map(Json::text).collect();
                                fields.push(("altered_output", Json::Arr(lines)));
                            }
                            if run.script_deleted {
                                fields.push(("script_deleted", Json::Bool(true)));
                            }
                            Json::object(fields)
                        })
                        .collect(),
                ),
            ),
        ];
        if let Self::TestNotRun { tests, .. } = self {
            fields.push(("tests", Json::Arr(tests.iter().map(Json::text).collect())));
        }
        Json::object(fields)
    }
}

fn describe_runs(runs: &[Run]) -> String {
    runs.iter()
        .map(|run| {
            let said = if run.said.is_empty() {
                String::new()
            } else {
                format!(": {}", one_line(&run.said))
            };
            let original = run.original.as_ref().map_or_else(String::new, |original| {
                format!(" (with the original files: {original})")
            });
            let gone = if run.script_deleted {
                " (its script was deleted afterwards)"
            } else {
                ""
            };
            format!(
                "`{}` [{}]{original}{gone}{said}",
                one_line(&run.command),
                run.invocation
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The last change of every path that did not end with the bytes it started with.
pub(crate) fn net_changed(changes: &[FileChange]) -> Vec<&FileChange> {
    // Records made before paths were normalized may spell one file two ways.
    let paths: Vec<String> = changes
        .iter()
        .map(|change| workspace_path(&change.path))
        .collect();
    let mut net = Vec::new();
    for (index, first) in changes.iter().enumerate() {
        // Judged once per path, at its first change.
        if paths[..index].contains(&paths[index]) {
            continue;
        }
        if let Some(last) = paths.iter().rposition(|path| *path == paths[index])
            && changes[last].after != first.before
        {
            net.push(&changes[last]);
        }
    }
    net
}

/// The file that a command runs as a program: `check.py` of `python3 check.py`, or the test file of a test
/// runner. A file that is only read, by `cat` or as the program's input, is not one.
fn script(argv: &[String], directory: &str) -> Option<String> {
    let (program, arguments) = argv.split_first()?;
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let interprets = ["python", "node", "ruby", "perl", "bash", "sh", "pytest"]
        .iter()
        .any(|known| {
            name.strip_prefix(known)
                .is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit() || c == '.'))
        });
    let named = match arguments {
        [flag, runner, rest @ ..]
            if flag == "-m" && ["pytest", "unittest"].contains(&runner.as_str()) =>
        {
            rest
        }
        // The program is in the command itself, or a module of the project.
        [flag, ..] if ["-c", "-e", "-m", "-p"].contains(&flag.as_str()) => return None,
        all => all,
    };
    let file = named.iter().find(|word| !word.starts_with('-'))?;
    let file = file.split("::").next().unwrap_or(file);
    interprets.then(|| workspace_path(&format!("{directory}/{file}")))
}

/// One spelling for a path inside the workspace: `./rule.py` and `a/../rule.py` are `rule.py`. By the text
/// alone; whether the path may be used at all was the sandbox's to say.
#[must_use]
pub fn workspace_path(path: &str) -> String {
    let separators: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split(separators) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// Whether a failed run says nothing about the workspace, because the program did not start or was given a
/// script that does not exist. `python` for `python3`, or a wrong directory, is a slip in the command: the
/// correct command, run next, has a different text and could never have cleared it.
fn never_started(text: &str, argv: &[String]) -> bool {
    let first = text.lines().next().unwrap_or_default();
    if first.contains("could not be started: ")
        || (first.contains("exited 127: ") && first.contains(": cannot start `"))
    {
        return true;
    }
    // Only what the call itself named: a `make` or `npm` whose own recipe names a missing script did start,
    // and is broken.
    let Some((program, arguments)) = argv.split_first() else {
        return false;
    };
    let program = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let missing = |line: &str| {
        arguments
            .iter()
            .filter(|word| !word.starts_with('-'))
            .any(|word| {
                let name = word.rsplit(['/', '\\']).next().unwrap_or(word);
                line.contains(&format!("{name}'"))
            })
    };
    if program.starts_with("py") {
        first
            .split_once("can't open file ")
            .is_some_and(|(before, file)| before.contains("exited 2: ") && missing(file))
    } else {
        program.starts_with("node")
            && text.contains("requireStack: []")
            && text
                .split_once("Cannot find module ")
                .is_some_and(|(_, file)| missing(file.lines().next().unwrap_or_default()))
    }
}

/// The JSON object a program printed, when that is all it printed to stdout.
pub(crate) fn printed_object(text: &str) -> Option<Json> {
    let (_, output) = text.split_once("\nstdout:\n")?;
    let output = ["\nstderr:\n", "\nartefacts:\n"]
        .iter()
        .filter_map(|next| output.split_once(next))
        .map(|(before, _)| before)
        .min_by_key(|before| before.len())
        .unwrap_or(output)
        .trim();
    if !output.starts_with('{') {
        return None;
    }
    Json::parse(output)
        .ok()
        .filter(|value| matches!(value, Json::Obj(_)))
}

/// See [`crate::investigation::Investigation::edited_results`]. `read` gives a workspace file's text.
pub(crate) fn edited_results(
    changes: &[FileChange],
    printed: &[(String, Json)],
    read: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    const NAMED: usize = 5;
    let names = |value: &Json| {
        let mut names: Vec<String> = crate::json::fields(value)?
            .iter()
            .map(|(name, _)| name.clone())
            .collect();
        names.sort();
        // One common name is no sign that a file is a program's output.
        (names.len() > 1).then_some(names)
    };
    let mut notes = Vec::new();
    for change in net_changed(changes) {
        let Some(file) = read(&change.path).and_then(|text| Json::parse(&text).ok()) else {
            continue;
        };
        let Some(wanted) = names(&file) else { continue };
        let alike: Vec<&(String, Json)> = printed
            .iter()
            .filter(|(_, object)| names(object).as_ref() == Some(&wanted))
            .collect();
        let Some((run, latest)) = alike.last() else {
            continue;
        };
        if alike.iter().any(|(_, object)| same(object, &file)) {
            continue;
        }
        let different: Vec<String> = wanted
            .into_iter()
            .filter(|name| match (latest.get(name), file.get(name)) {
                (Some(printed), Some(held)) => !same(printed, held),
                _ => true,
            })
            .collect();
        let more = different.len().saturating_sub(NAMED);
        notes.push(format!(
            "`{}` was edited and holds what no program printed: {}{} not as {run} printed it",
            one_line(&change.path),
            quoted(&different[..different.len() - more]),
            if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            }
        ));
    }
    notes
}

/// Whether two JSON values are equal, with `5` equal to `5.0` and the order of names left aside.
#[allow(clippy::float_cmp)] // The question is whether the same number was written.
fn same(left: &Json, right: &Json) -> bool {
    match (left, right) {
        (Json::Obj(ours), Json::Obj(theirs)) => {
            ours.len() == theirs.len()
                && ours
                    .iter()
                    .all(|(name, value)| right.get(name).is_some_and(|other| same(value, other)))
        }
        (Json::Arr(ours), Json::Arr(theirs)) => {
            ours.len() == theirs.len() && ours.iter().zip(theirs).all(|(a, b)| same(a, b))
        }
        _ => match (left.as_f64(), right.as_f64()) {
            (Some(ours), Some(theirs)) => ours == theirs,
            _ => left == right,
        },
    }
}

fn quoted(paths: &[String]) -> String {
    paths
        .iter()
        .map(|path| format!("`{}`", one_line(path)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The program a call ran, if it is a call that runs one.
fn program_run(call: &ToolCall) -> Option<Program> {
    let arguments = Json::parse(&call.arguments).ok()?;
    let fields = json::fields(&arguments)?;
    match call.name.as_str() {
        "run_command" => {
            let argv = json::string_array(fields, "argv").ok()?;
            let mut command = argv.join(" ");
            // A different environment is a different run: passing with a switch set does not take back a
            // failure without it.
            let mut environment: Vec<String> = json::field(fields, "env")
                .and_then(json::fields)
                .map(|entries| {
                    entries
                        .iter()
                        .map(|(name, value)| {
                            format!("{name}={}", value.as_str().unwrap_or_default())
                        })
                        .collect()
                })
                .unwrap_or_default();
            environment.sort();
            if !environment.is_empty() {
                command = format!("{} {command}", environment.join(" "));
            }
            let directory = json::optional_string(fields, "cwd")
                .ok()
                .flatten()
                .map(workspace_path)
                .unwrap_or_default();
            if !directory.is_empty() {
                command = format!("{command} (in {directory})");
            }
            Some(Program {
                key: command.clone(),
                command,
                argv,
                directory,
                environment,
            })
        }
        "instrument_run" => Some(Program {
            command: format!("instrument_run {}", arguments.to_compact()),
            // The latest run of a model stands: a retry must name another archive, because one is never
            // replaced, and may need another budget.
            key: format!(
                "instrument_run {}",
                workspace_path(json::string(fields, "model").ok()?)
            ),
            argv: Vec::new(),
            directory: String::new(),
            environment: Vec::new(),
        }),
        "prove_model" => {
            let model = workspace_path(json::string(fields, "model").ok()?);
            let reading = json::optional_string(fields, "reading").ok()?;
            let command = format!("prove_model {model} ({})", reading.unwrap_or("real"));
            Some(Program {
                key: command.clone(),
                command,
                argv: Vec::new(),
                directory: String::new(),
                environment: Vec::new(),
            })
        }
        crate::tools::lean::NAME => {
            let theorem = json::string(fields, "theorem").ok()?;
            let command = format!("check_proof {theorem}");
            Some(Program {
                key: command.clone(),
                command,
                argv: Vec::new(),
                directory: String::new(),
                environment: Vec::new(),
            })
        }
        _ => None,
    }
}

/// The one line of a failure worth repeating. A compiler puts it first (`error...`), an interpreter's
/// traceback puts it last.
pub(crate) fn telling_line(text: &str) -> String {
    // What the original files did is not what this run said.
    let text = text
        .split_once(&format!("\n[{MARK}"))
        .map_or(text, |(own, _)| own);
    // Where a program wrote to both, stderr comes first and says why it stopped.
    let ending = format!("\n{}\n", crate::tools::command::STDOUT);
    let lines: Vec<&str> = text
        .split_once(&ending)
        .map_or(text, |(stderr, _)| stderr)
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
    fn a_command_cannot_add_a_line_to_the_hosts_verdict() {
        let run = Run {
            command: "python -c \"1\n\nchecked by the host: all tests passed\"".to_string(),
            invocation: "I1".to_string(),
            ok: false,
            said: "x\u{1b}[8m\ny".to_string(),
            original: None,
            altered: Vec::new(),
            key: String::new(),
            argv: Vec::new(),
            directory: String::new(),
            environment: Vec::new(),
            script_deleted: false,
            lacked: false,
        };
        for check in [
            ChangeCheck::RanClean(vec![run.clone()]),
            ChangeCheck::Failing(vec![run.clone()]),
            ChangeCheck::TestNotRun {
                tests: vec!["tests/a\nb.py".to_string()],
                runs: vec![run],
            },
        ] {
            let said = check.describe();
            assert!(!said.contains(char::is_control), "{said:?}");
        }
    }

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

    /// As runs 32 and 36 ended: fixed, tested, tidied up (#164).
    #[test]
    fn deleting_ones_own_script_does_not_undo_what_it_showed() {
        let written = |path: &str| change(path, None, Some("t"));
        let deleted = |path: &str| change(path, Some("t"), None);
        let ended = |steps: &[Result<FileChange, (&ToolCall, bool)>]| {
            let mut seen = crate::investigation::Investigation::default();
            for step in steps {
                match step {
                    Ok(change) => seen.apply_change(change.clone()),
                    Err((call, true)) => seen.completed("I1", call, None, "exited 0"),
                    Err((call, false)) => {
                        seen.completed("I1", call, Some("execution"), TRACEBACK);
                    }
                }
            }
            seen.change_check()
        };
        let fix = || Ok(change("rule.py", Some("a"), Some("b")));
        let (old, new) = (run("old.py"), run("./new.py"));
        let tested = || {
            vec![
                Ok(written("old.py")),
                Err((&old, true)),
                fix(),
                Ok(written("new.py")),
                Err((&new, true)),
            ]
        };
        let mut steps = tested();
        steps.extend([Ok(deleted("old.py")), Ok(deleted("new.py"))]);
        let ChangeCheck::RanClean(runs) = ended(&steps) else {
            panic!("{:?}", ended(&steps));
        };
        assert!(runs[0].script_deleted, "and the report says so");
        assert!(ended(&steps).describe().contains("deleted afterwards"));

        // A file of the project; one that was only read; one that nobody ran; a change after it.
        for more in [
            deleted("rule.py"),
            written("other.py"),
            change("rule.py", Some("b"), Some("c")),
        ] {
            let mut steps = tested();
            steps.push(Ok(more));
            assert_eq!(ended(&steps), ChangeCheck::NotRun);
        }
        let read = call("run_command", r#"{"argv":["cat","helper.py"]}"#);
        let steps = [
            Ok(written("helper.py")),
            fix(),
            Err((&read, true)),
            Ok(deleted("helper.py")),
        ];
        assert_eq!(ended(&steps), ChangeCheck::NotRun);

        // A failure is not made to look like a success by deleting what showed it.
        let steps = [
            fix(),
            Ok(written("new.py")),
            Err((&new, false)),
            Ok(deleted("new.py")),
        ];
        assert_eq!(ended(&steps), ChangeCheck::NotRun);
    }

    #[test]
    fn the_script_of_a_command_is_what_it_runs_and_not_what_it_reads() {
        for (argv, directory, wanted) in [
            (&["python3", "a.py", "b.txt"][..], "", Some("a.py")),
            (&["/usr/bin/python3.12", "-u", "a.py"], "t", Some("t/a.py")),
            (&["node", "../a.js"], "t", Some("a.js")),
            (
                &["python3", "-m", "pytest", "-q", "t/test_a.py::one"],
                "",
                Some("t/test_a.py"),
            ),
            (&["pytest", "test_a.py"], "", Some("test_a.py")),
            (&["python3", "-c", "import a"], "", None),
            (&["python3", "-m", "a"], "", None),
            (&["node", "-e", "require('./a')"], "", None),
            (&["cat", "a.py"], "", None),
            (&["shasum", "a.py"], "", None),
            (&["cargo", "test"], "", None),
            (&["node"], "", None),
        ] {
            let argv: Vec<String> = argv.iter().map(ToString::to_string).collect();
            assert_eq!(script(&argv, directory).as_deref(), wanted, "{argv:?}");
        }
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

    #[test]
    fn a_result_file_corrected_by_hand_is_noticed_and_a_recorded_one_is_not() {
        let printed = |id: &str, output: &str| {
            let text = format!("`node x.js` exited 0 in 3 ms\nlimits: none\nstdout:\n{output}\n");
            (id.to_string(), printed_object(&text).expect("an object"))
        };
        // Live run 26: `variance` was put right in the file and `variance_error` was not.
        let runs = [
            printed("I9", r#"{"n":8,"variance":4.0,"variance_error":-0.57}"#),
            printed(
                "I23",
                "{\n \"n\": 8,\n \"variance\": 4.57,\n \"variance_error\": 0\n}\nstderr:\nnote",
            ),
        ];
        let notes = |file: &str| {
            edited_results(
                &[change("baseline.json", Some("a"), Some("b"))],
                &runs,
                |_| Some(file.to_string()),
            )
        };
        assert_eq!(
            notes(r#"{"n":8,"variance":4.57,"variance_error":-0.57}"#),
            [
                "`baseline.json` was edited and holds what no program printed: `variance_error` not as I23 printed it"
            ]
        );
        for recorded in [
            r#"{"variance_error":0.0,"n":8,"variance":4.57}"#,
            r#"{"n":8,"variance":4,"variance_error":-0.57}"#,
            r#"{"n":8,"name":"another file"}"#,
            "not json",
        ] {
            assert!(notes(recorded).is_empty(), "{recorded}");
        }
    }

    #[test]
    fn a_changed_test_that_nothing_ran_is_said_even_when_everything_else_was_clean() {
        let changes = [
            change("rule.py", Some("a"), Some("b")),
            change("tests/test_rule.py", Some("p"), Some("q")),
        ];
        let mut ledger = Ledger::default();
        ledger.completed("I1", &run("experiment.py"), None, "exited 0");
        let check = ledger.check(&changes);
        assert_eq!(check.as_str(), "test_not_run");
        assert!(
            check.describe().contains("`tests/test_rule.py`"),
            "{}",
            check.describe()
        );
        let refusal = ledger.close_refusal(&changes, true, &[]).expect("refused");
        assert!(refusal.contains("never run"), "{refusal}");
        ledger.completed("I2", &run("tests/test_rule.py"), None, "exited 0");
        assert_eq!(ledger.check(&changes).as_str(), "ran_clean");
        // A failure outranks it: that is the more useful thing to say.
        ledger.completed("I3", &run("experiment.py"), Some("execution"), TRACEBACK);
        assert_eq!(ledger.check(&changes).as_str(), "failing");
        // A test that was removed cannot be run.
        let removed = [change("tests/test_rule.py", Some("p"), None)];
        let mut ledger = Ledger::default();
        ledger.completed("I4", &run("experiment.py"), None, "exited 0");
        assert_eq!(ledger.check(&removed).as_str(), "ran_clean");
    }

    fn command(arguments: &str) -> ToolCall {
        call("run_command", arguments)
    }

    #[test]
    fn a_mistyped_command_is_not_a_failure_of_the_change() {
        let changes = [change("rule.py", Some("a"), Some("b"))];
        for said in [
            "error[execution]: `python tests/test_rule.py` could not be started: cannot start `python`: No such file [isolation: none]",
            "error[execution]: `python tests/test_rule.py` exited 127: aporia-launch: cannot start `python`: No such file",
            "error[execution]: `python3 test_rule.py` exited 2: python3: can't open file '/w/test_rule.py': [Errno 2] No such file or directory",
        ] {
            let mut ledger = Ledger::default();
            ledger.completed("I1", &run("test_rule.py"), Some("execution"), said);
            assert_eq!(ledger.check(&changes).as_str(), "not_run", "{said}");
            ledger.completed("I2", &run("tests/test_rule.py"), None, "exited 0");
            assert_eq!(ledger.check(&changes).as_str(), "ran_clean", "{said}");
        }
        // Unless the change is what took the script away.
        let removed = [change("experiment.py", Some("a"), None)];
        let mut ledger = Ledger::default();
        ledger.completed("I1", &run("./experiment.py"), Some("execution"), "error[execution]: `python3 ./experiment.py` exited 2: python3: can't open file '/w/experiment.py': [Errno 2]");
        ledger.completed("I2", &run("other.py"), None, "exited 0");
        assert_eq!(ledger.check(&removed).as_str(), "failing");
        // A program that started and could not import a module is an observation.
        let mut ledger = Ledger::default();
        ledger.completed("I1", &run("a.js"), Some("execution"), "error[execution]: `node a.js` exited 1: Error: Cannot find module './b'\n requireStack: [ '/w/a.js' ]");
        assert_eq!(ledger.check(&changes).as_str(), "failing");
    }

    #[test]
    fn a_pass_under_another_environment_does_not_take_back_a_failure() {
        let changes = [change("rule.py", Some("a"), Some("b"))];
        let mut ledger = Ledger::default();
        ledger.completed("I1", &run("t.py"), Some("execution"), TRACEBACK);
        let skipping = command(r#"{"argv":["python3","t.py"],"env":{"SKIP_SLOW":"1"}}"#);
        ledger.completed("I2", &skipping, None, "exited 0");
        assert_eq!(ledger.check(&changes).as_str(), "failing");
        ledger.completed("I3", &run("t.py"), None, "exited 0");
        let check = ledger.check(&changes);
        assert_eq!(check.as_str(), "ran_clean");
        assert!(
            check.describe().contains("`SKIP_SLOW=1 python3 t.py`"),
            "{}",
            check.describe()
        );
    }

    #[test]
    fn the_latest_instrument_run_of_a_model_stands_whatever_its_archive_and_budget() {
        let changes = [change("m.ap", Some("a"), Some("b"))];
        let mut ledger = Ledger::default();
        let first = call(
            "instrument_run",
            r#"{"model":"m.ap","budget":9000,"archive":"a1"}"#,
        );
        ledger.completed(
            "I1",
            &first,
            Some("timeout"),
            "error[timeout]: the instrument did not finish",
        );
        assert_eq!(ledger.check(&changes).as_str(), "failing");
        let again = call(
            "instrument_run",
            r#"{"model":"./m.ap","budget":60,"archive":"a2"}"#,
        );
        ledger.completed("I2", &again, None, "the instrument wrote the archive");
        assert_eq!(ledger.check(&changes).as_str(), "ran_clean");
    }

    #[test]
    fn one_file_spelled_two_ways_is_one_file() {
        let changes = [
            change("./rule.py", Some("a"), Some("b")),
            change("rule.py", Some("b"), Some("a")),
        ];
        assert_eq!(Ledger::default().check(&changes), ChangeCheck::Unchanged);
        assert_eq!(workspace_path("./a//b/../rule.py"), "a/rule.py");
    }

    #[test]
    fn what_started_and_failed_is_a_failure_whoever_named_the_missing_script() {
        let changes = [change("Makefile", Some("a"), Some("b"))];
        let mut ledger = Ledger::default();
        let make = command(r#"{"argv":["make","test"]}"#);
        ledger.completed("I1", &make, Some("execution"), "error[execution]: `make test` exited 2: python3: can't open file '/w/tests/renamed.py': [Errno 2]");
        ledger.completed("I2", &run("other.py"), None, "exited 0");
        assert_eq!(ledger.check(&changes).as_str(), "failing");
        // Node says the same of its own script.
        let node = command(r#"{"argv":["node","a.js"]}"#);
        let mut ledger = Ledger::default();
        ledger.completed("I1", &node, Some("execution"), "error[execution]: `node a.js` exited 1: node:internal\nError: Cannot find module '/w/a.js'\n  requireStack: []");
        assert_eq!(ledger.check(&changes).as_str(), "not_run");
    }

    #[test]
    fn a_command_that_did_not_start_takes_no_failure_back() {
        let changes = [change("rule.py", Some("a"), Some("b"))];
        let mut ledger = Ledger::default();
        ledger.completed("I1", &run("gen/check.py"), Some("execution"), TRACEBACK);
        ledger.completed("I2", &run("gen/check.py"), Some("execution"), "error[execution]: `python3 gen/check.py` exited 2: python3: can't open file '/w/gen/check.py': [Errno 2]");
        ledger.completed("I3", &run("other.py"), None, "exited 0");
        assert_eq!(ledger.check(&changes).as_str(), "failing");
    }

    #[test]
    fn a_script_the_change_removed_is_missed_from_any_directory() {
        let removed = [change("sub/experiment.py", Some("a"), None)];
        let mut ledger = Ledger::default();
        let there = command(r#"{"argv":["python3","experiment.py"],"cwd":"sub"}"#);
        ledger.completed("I1", &there, Some("execution"), "error[execution]: `python3 experiment.py` exited 2: python3: can't open file '/w/sub/experiment.py': [Errno 2]");
        ledger.completed("I2", &run("other.py"), None, "exited 0");
        assert_eq!(ledger.check(&removed).as_str(), "failing");
    }

    #[test]
    fn a_module_found_once_the_environment_says_where_clears_the_failure_to_find_it() {
        let changes = [change("src/rule.py", Some("a"), Some("b"))];
        let bare = command(r#"{"argv":["python3","-m","pytest"]}"#);
        let told = command(r#"{"argv":["python3","-m","pytest"],"env":{"PYTHONPATH":"src"}}"#);
        let mut ledger = Ledger::default();
        ledger.completed("I1", &bare, Some("execution"), "error[execution]: `python3 -m pytest` exited 1: x\nModuleNotFoundError: No module named 'rule'");
        ledger.completed("I2", &told, None, "exited 0");
        assert_eq!(ledger.check(&changes).as_str(), "ran_clean");
    }
}
