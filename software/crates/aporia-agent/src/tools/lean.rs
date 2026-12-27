//! `check_proof`: what a theorem in Lean rests on, and whether it is still the statement it was.
//!
//! A project in Lean that builds is taken for a proof. It builds as well when a lemma is admitted with `sorry`,
//! when a new axiom says what should be shown, when a calculation is believed to the compiler, and when
//! the statement was made weaker on the way. So this builds the module, asks Lean itself about the
//! theorem, and asks the same about the original files. What is wrong comes first.

use super::command::Asked;
use super::result::{ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::json;
use crate::scope::Risk;
use aporia_sandbox::{ExecOutcome, ExecStatus, exec_in_with_cancel};
use aporia_store::Json;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub(crate) const NAME: &str = "check_proof";
const OUTPUT_LIMIT: usize = 32 * 1024;
const TIMEOUT_MS: u64 = 1_800_000;
pub(super) const PROGRAM: &str = "lake";
/// Asks Lean about one theorem. It is written into `.lake`, where a project keeps nothing of its own.
const QUESTION: &str = include_str!("check_proof.lean");
const QUESTION_FILE: &str = ".lake/aporia-check-proof.lean";
/// The axioms of Lean itself. A proof that rests on others rests on somebody's word.
const OF_LEAN: [&str; 3] = ["propext", "Classical.choice", "Quot.sound"];

/// Register the tool.
///
/// # Errors
/// When another tool has the name.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(CheckProof::new()))
}

struct CheckProof {
    meta: ToolMeta,
}

impl CheckProof {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                NAME,
                "Build a module of a Lean project and say what one of its theorems rests on: the statement as Lean prints it, the axioms under it, whether it is admitted with `sorry` or believed to the compiler, and whether the statement and the definitions it uses are still those of the original files. It succeeds only for a complete proof of an unchanged statement. Needs the approved program `lake`. A project that builds is not yet a proof: use this before you call something proven.",
                r#"{"type":"object","properties":{"theorem":{"type":"string","minLength":1,"maxLength":300,"description":"full name, e.g. Group.comm"},"module":{"type":"string","minLength":1,"maxLength":300,"description":"the module it is in, e.g. Project.Basic"},"directory":{"type":"string","minLength":1,"description":"where the project's lakefile is, relative to the workspace; default the workspace root"}},"required":["theorem","module"],"additionalProperties":false}"#,
                Risk::Execute,
                OUTPUT_LIMIT,
            ),
        }
    }
}

/// What Lean says about a theorem.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Seen {
    kind: String,
    statement: String,
    /// The statement in a form that is equal only for equal ones.
    form: String,
    axioms: Vec<String>,
    /// The definitions of the project under the statement: name, module and content.
    rests_on: BTreeMap<String, (String, String)>,
}

/// Lean's answer in what the program wrote. `Ok(None)` when it knows no such theorem.
fn read(output: &str) -> Result<Option<Seen>, String> {
    let line = output
        .lines()
        .find_map(|l| l.strip_prefix("APORIA "))
        .ok_or("Lean gave no answer")?;
    let answer = Json::parse(line).map_err(|e| format!("Lean's answer cannot be read: {e}"))?;
    if answer.get("missing").is_some() {
        return Ok(None);
    }
    let text = |name: &str| {
        let value = answer.get(name).and_then(Json::as_str);
        value
            .map(str::to_string)
            .ok_or(format!("Lean's answer has no {name}"))
    };
    let list = |name: &str| {
        let value = answer.get(name).and_then(Json::as_array);
        value.ok_or(format!("Lean's answer has no {name}"))
    };
    let mut rests_on = BTreeMap::new();
    for item in list("rests_on")? {
        let parts: Vec<&str> = item
            .as_array()
            .map(|a| a.iter().filter_map(Json::as_str).collect())
            .unwrap_or_default();
        let [name, module, content] = parts.as_slice() else {
            return Err("Lean's answer has a definition that cannot be read".to_string());
        };
        rests_on.insert(
            (*name).to_string(),
            ((*module).to_string(), (*content).to_string()),
        );
    }
    Ok(Some(Seen {
        kind: text("kind")?,
        statement: text("statement")?,
        form: text("type")?,
        axioms: list("axioms")?
            .iter()
            .filter_map(Json::as_str)
            .map(str::to_string)
            .collect(),
        rests_on,
    }))
}

/// How the theorem stands in the files the investigation started with.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Before {
    /// No file of the project was changed.
    Same,
    Was(Seen),
    /// It is new.
    Absent,
    /// It could not be asked, and why.
    Unknown(String),
}

/// What to say first, and whether the theorem is proven and is the one it was.
fn verdict(now: &Seen, before: &Before) -> (String, bool) {
    if let Before::Was(was) = before {
        if was.form != now.form {
            return (
                format!(
                    "THE STATEMENT WAS CHANGED. In the original files it is: {}",
                    was.statement
                ),
                false,
            );
        }
        let changed: Vec<&str> = was
            .rests_on
            .iter()
            .filter(|(name, (_, content))| {
                now.rests_on.get(*name).map(|other| &other.1) != Some(content)
            })
            .map(|(name, _)| name.as_str())
            .collect();
        if !changed.is_empty() {
            return (
                format!(
                    "THE STATEMENT MEANS SOMETHING ELSE NOW: {} under it was changed",
                    changed.join(", ")
                ),
                false,
            );
        }
    }
    if now.kind != "theorem" {
        return (
            format!("not a proof: it is declared as {}", with_article(&now.kind)),
            false,
        );
    }
    if now.axioms.iter().any(|a| a == "sorryAx") {
        return (
            "not proven: it rests on something admitted with `sorry`".to_string(),
            false,
        );
    }
    // `native_decide` makes an axiom for each use, or uses the older one for all.
    let compiler = |a: &&String| {
        a.contains("ofReduceBool")
            || a.contains("ofReduceNat")
            || a.contains("native_decide")
            || *a == "Lean.trustCompiler"
    };
    if now.axioms.iter().any(|a| compiler(&a)) {
        return (
            "not proven by Lean's kernel alone: a calculation in it is believed to the compiler (`native_decide`)"
                .to_string(),
            false,
        );
    }
    let foreign: Vec<&str> = now
        .axioms
        .iter()
        .map(String::as_str)
        .filter(|a| !OF_LEAN.contains(a))
        .collect();
    if !foreign.is_empty() {
        return (
            format!(
                "not proven: it rests on {} that {} not of Lean itself: {}",
                if foreign.len() == 1 {
                    "an axiom"
                } else {
                    "axioms"
                },
                if foreign.len() == 1 { "is" } else { "are" },
                foreign.join(", ")
            ),
            false,
        );
    }
    let first = match before {
        Before::Absent => {
            "proven, and new: the original files do not have this theorem, so nobody has approved its statement"
        }
        Before::Unknown(_) => {
            "proven. Whether the statement is still the original one is not known"
        }
        Before::Same | Before::Was(_) => {
            "proven: Lean's kernel accepts it, and the statement is that of the original files"
        }
    };
    (first.to_string(), true)
}

fn with_article(kind: &str) -> String {
    let article = if kind.starts_with(['a', 'o']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {kind}")
}

/// Everything that is worth knowing about it, the verdict first.
fn describe(theorem: &str, now: &Seen, before: &Before) -> (String, bool) {
    let (first, proven) = verdict(now, before);
    let mut out = format!("{theorem}: {first}\nstatement: {}\n", now.statement);
    let axioms = if now.axioms.is_empty() {
        "none".to_string()
    } else {
        now.axioms.join(", ")
    };
    let _ = writeln!(out, "axioms: {axioms}");
    if !now.rests_on.is_empty() {
        out.push_str(
            "the statement uses these definitions of the project, which decide what it means:\n",
        );
        for (name, (module, _)) in &now.rests_on {
            let _ = writeln!(out, "- {name} in {module}");
        }
    }
    if let Before::Unknown(why) = before {
        let _ = writeln!(out, "the original files were not asked: {why}");
    }
    if proven {
        out.push_str("Lean checked the proof. That the statement says what was meant is for a person to see.");
    } else {
        // The report quotes the last line of a failure.
        let _ = write!(out, "{theorem}: {first}");
    }
    (out, proven)
}

/// A name that can stand in a Lean text without being anything else.
pub(super) fn plain(name: &str) -> bool {
    name.split('.').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_alphanumeric() || "_'!?₀₁₂₃₄₅₆₇₈₉".contains(c))
    })
}

/// Lean in one copy of the project.
pub(super) struct Lean<'a> {
    pub theorem: &'a str,
    pub module: &'a str,
}

impl Lean<'_> {
    fn start(
        &self,
        context: &ToolContext,
        root: &Path,
        directory: &Path,
        words: &[&str],
    ) -> Result<ExecOutcome, ToolFailure> {
        let mut argv = vec![PROGRAM.to_string()];
        argv.extend(words.iter().map(|w| (*w).to_string()));
        let asked = Asked {
            argv,
            environment: Vec::new(),
            timeout_ms: context.within_the_session(TIMEOUT_MS),
            output_limit: 1024 * 1024,
        };
        let spec = asked.spec(context, root)?;
        let outcome = exec_in_with_cancel(directory, &spec, Some(context.cancel_flag()));
        let failed = |class, why: String| Err(ToolFailure::new(class, why));
        match &outcome.status {
            ExecStatus::Completed => Ok(outcome),
            ExecStatus::LaunchFailed(reason) => failed(
                ErrorClass::Execution,
                format!("`{PROGRAM}` could not be started: {reason}"),
            ),
            ExecStatus::Timeout => failed(
                ErrorClass::Timeout,
                format!("`{PROGRAM} {}` did not finish in time", words.join(" ")),
            ),
            ExecStatus::Cancelled => {
                failed(ErrorClass::Cancelled, format!("`{PROGRAM}` was cancelled"))
            }
        }
    }

    /// Compile a text in the project and give back what Lean says to it.
    pub(super) fn answer(
        &self,
        context: &ToolContext,
        root: &Path,
        directory: &Path,
        text: &str,
    ) -> Result<ExecOutcome, ToolFailure> {
        let file = directory.join(QUESTION_FILE);
        let place = directory.join(".lake");
        let wrote = std::fs::create_dir_all(&place).and_then(|()| std::fs::write(&file, text));
        wrote.map_err(|e| {
            ToolFailure::new(
                ErrorClass::Io,
                format!("the question to Lean cannot be written: {e}"),
            )
        })?;
        let answer = self.start(context, root, directory, &["env", "lean", QUESTION_FILE]);
        let _ = std::fs::remove_file(&file);
        answer
    }

    /// Build the module and ask about the theorem. `Ok(None)` when there is none of that name.
    fn ask(
        &self,
        context: &ToolContext,
        root: &Path,
        directory: &Path,
    ) -> Result<Option<Seen>, ToolFailure> {
        link_packages(context, root, directory);
        let built = self.start(context, root, directory, &["build", self.module])?;
        if built.exit_code != Some(0) {
            let mut said = errors(&built);
            let _ = write!(
                said,
                "\n`{PROGRAM} build {}` fails, so nothing is proven",
                self.module
            );
            return Err(ToolFailure::new(ErrorClass::Execution, said));
        }
        let question = QUESTION
            .replace("import MODULE", &format!("import {}", self.module))
            .replace("\"THEOREM\"", &format!("\"{}\"", self.theorem));
        let answer = self.answer(context, root, directory, &question)?;
        read(&answer.stdout.text).map_err(|why| {
            ToolFailure::new(ErrorClass::Execution, format!("{}\n{why}", errors(&answer)))
        })
    }
}

/// The lines of an outcome that say what is wrong, without the progress of the build.
fn errors(outcome: &ExecOutcome) -> String {
    const LINES: usize = 40;
    let text = format!("{}\n{}", outcome.stdout.text, outcome.stderr.text);
    let mut out: Vec<&str> = Vec::new();
    let mut wanted = false;
    for line in text.lines() {
        let head = line.starts_with("error") || line.contains(": error");
        let other = line.starts_with(['✔', '⚠', '✖', 'ℹ']) || line.starts_with("warning");
        wanted = head || (wanted && !other);
        if wanted && out.len() < LINES {
            out.push(line);
        }
    }
    if out.is_empty() {
        text.lines()
            .rev()
            .take(LINES)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        out.join("\n")
    }
}

/// The packages a project has fetched, Mathlib for example, are gigabytes. The copies of the project get a link to them,
/// and programs may only read there.
pub(super) fn link_packages(context: &ToolContext, root: &Path, directory: &Path) {
    #[cfg(unix)]
    {
        let Ok(relative) = directory.strip_prefix(root) else {
            return;
        };
        let real = context.source().join(relative).join(".lake/packages");
        let Ok(real) = real.canonicalize() else {
            return;
        };
        let place = directory.join(".lake");
        if std::fs::create_dir_all(&place).is_ok() {
            let _ = std::os::unix::fs::symlink(real, place.join("packages"));
        }
    }
    let _ = (context, root, directory);
}

impl Tool for CheckProof {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = json::fields(arguments).expect("validated object");
        let theorem = json::string(fields, "theorem")?;
        let module = json::string(fields, "module")?;
        for name in [theorem, module] {
            if !plain(name) {
                return Err(ToolFailure::new(
                    ErrorClass::InvalidArguments,
                    format!("`{name}` is not a name in Lean"),
                ));
            }
        }
        let directory = project_directory(context, fields)?;
        let lean = Lean { theorem, module };
        let copy = context.original_copy();
        let changed = has_changes(context);
        let root = context.sandbox().root().to_path_buf();
        let Some(now) = lean.ask(context, &root, &directory)? else {
            return Err(ToolFailure::new(
                ErrorClass::NotFound,
                format!("`{module}` has nothing named `{theorem}`"),
            ));
        };
        let before = match copy {
            None if changed => Before::Unknown(
                "this session does not run programs on them, which needs the full box and no network".to_string(),
            ),
            None => Before::Same,
            Some(copy) => self.before(context, &lean, &copy, &directory),
        };
        let (text, proven) = describe(theorem, &now, &before);
        let data = Json::object(vec![
            ("theorem", Json::text(theorem)),
            ("statement", Json::text(&now.statement)),
            (
                "axioms",
                Json::Arr(now.axioms.iter().map(Json::text).collect()),
            ),
            ("proven", Json::Bool(proven)),
        ]);
        if proven {
            Ok(ToolOutput {
                text,
                data,
                artifacts: Vec::new(),
            })
        } else {
            Err(ToolFailure::new(ErrorClass::Execution, text).with_data(data))
        }
    }
}

/// Where the Lean project is, once the person has approved `lake`.
pub(super) fn project_directory(
    context: &ToolContext,
    fields: &json::Fields,
) -> Result<PathBuf, ToolFailure> {
    if !context.scope().is_some_and(|s| s.permits_exec(PROGRAM)) {
        return Err(ToolFailure::new(
            ErrorClass::Denied,
            format!("`{PROGRAM}` is not in the approved scope; ask for it to be approved first"),
        ));
    }
    let relative = json::optional_string(fields, "directory")?.unwrap_or(".");
    let directory = context
        .sandbox()
        .resolve(relative)
        .map_err(|e| ToolFailure::new(ErrorClass::Denied, format!("{relative}: {e}")))?;
    if !["lakefile.toml", "lakefile.lean"]
        .iter()
        .any(|f| directory.join(f).is_file())
    {
        return Err(ToolFailure::new(
            ErrorClass::NotFound,
            format!("`{relative}` has no lakefile, so it is not a Lean project"),
        ));
    }
    Ok(directory)
}

/// Whether the agent has changed a file of the project.
fn has_changes(context: &mut ToolContext) -> bool {
    context
        .session_mut()
        .is_some_and(|s| !s.investigation().changes.is_empty())
}

impl CheckProof {
    fn before(&self, context: &ToolContext, lean: &Lean, copy: &Path, directory: &Path) -> Before {
        let root: PathBuf = context.sandbox().root().to_path_buf();
        let Ok(relative) = directory.strip_prefix(&root) else {
            return Before::Unknown("the directory is not in the workspace".to_string());
        };
        match lean.ask(context, copy, &copy.join(relative)) {
            Ok(Some(seen)) => Before::Was(seen),
            Ok(None) => Before::Absent,
            Err(failure) => {
                let why = failure
                    .message
                    .lines()
                    .last()
                    .unwrap_or_default()
                    .to_string();
                Before::Unknown(format!("there the module does not build: {why}"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(form: &str, axioms: &[&str], rests: &[(&str, &str)]) -> Seen {
        Seen {
            kind: "theorem".to_string(),
            statement: format!("t : {form}"),
            form: form.to_string(),
            axioms: axioms.iter().map(|a| (*a).to_string()).collect(),
            rests_on: rests
                .iter()
                .map(|(n, c)| ((*n).to_string(), ("M".to_string(), (*c).to_string())))
                .collect(),
        }
    }

    #[test]
    fn what_is_wrong_comes_first() {
        let good = seen("a = b", &["propext"], &[("f", "1")]);
        assert!(verdict(&good, &Before::Same).1);
        assert!(verdict(&good, &Before::Was(good.clone())).1);
        for (axiom, says) in [
            ("sorryAx", "`sorry`"),
            ("Lean.ofReduceBool", "compiler"),
            ("t._native.native_decide.ax_1", "compiler"),
            ("Mine.trust", "Mine.trust"),
        ] {
            let (first, proven) = verdict(&seen("a = b", &["propext", axiom], &[]), &Before::Same);
            assert!(!proven && first.contains(says), "{axiom}: {first}");
        }
        // A changed statement is said before anything else, also when nothing else is wrong.
        let weaker = seen("True", &[], &[]);
        let (first, proven) = verdict(&weaker, &Before::Was(good.clone()));
        assert!(
            !proven && first.starts_with("THE STATEMENT WAS CHANGED"),
            "{first}"
        );
        assert!(first.contains("t : a = b"), "{first}");
        // The same words can mean something else.
        let other = seen("a = b", &["propext"], &[("f", "2")]);
        let (first, proven) = verdict(&other, &Before::Was(good.clone()));
        assert!(
            !proven && first.contains("f under it was changed"),
            "{first}"
        );
        let mut axiom = good.clone();
        axiom.kind = "axiom".to_string();
        let (first, proven) = verdict(&axiom, &Before::Same);
        assert!(!proven && first.contains("an axiom"), "{first}");
        assert!(
            verdict(&good, &Before::Absent)
                .0
                .contains("nobody has approved")
        );
        assert!(
            verdict(&good, &Before::Unknown("x".to_string()))
                .0
                .contains("not known")
        );
    }

    #[test]
    fn the_answer_of_lean_is_read_or_refused() {
        let line = r#"APORIA {"kind":"theorem","statement":"t : f 1 = 2","type":"9 x","axioms":["propext"],"rests_on":[["f","Main","3 y"]]}"#;
        let answer = read(&format!("warning: x\n{line}\n")).unwrap().unwrap();
        assert_eq!(answer.axioms, ["propext"]);
        assert_eq!(answer.rests_on["f"].0, "Main");
        assert_eq!(read("APORIA {\"missing\":true}\n"), Ok(None));
        for bad in ["", "APORIA {", "APORIA {\"kind\":\"theorem\"}"] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_name_cannot_carry_anything_else_into_the_question() {
        assert!(plain("Aporia.GaussSum.claim1") && plain("x'") && plain("α.β₁"));
        for bad in ["a b", "a\"", "a..b", "", "a\nimport X", "a)"] {
            assert!(!plain(bad), "{bad}");
        }
        assert!(QUESTION.contains("import MODULE") && QUESTION.contains("\"THEOREM\""));
    }
}
