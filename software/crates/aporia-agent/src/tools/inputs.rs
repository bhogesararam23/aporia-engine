//! What a change does to inputs nobody thought of: the old and the new function on many of them (#171).
//!
//! In the field trial two of six repairs altered results that had been right, and nobody saw it: a model tries
//! what it thinks of. Here it names a function and an example, and the host makes a thousand inputs like it,
//! calls the original function and the changed one with each, and says which results differ. That is no
//! judgement. A right repair changes results as well; that is what it is for.
//!
//! Most of the differences are then the wanted ones, and a broken one hides among them. So they are grouped by
//! what happened to the result and by the lines that ran, and the shortest input of each group is shown (#222).
//! In `software/research/combined` this shows a broken result within five examples in 77 to 80% of the hard cases.
//! Which group comes first was settled by a repair that a model got wrong (run 32): see [`Rank`].
//!
//! Both runs happen in the full box or not at all, without a network and with the files read-only: a function
//! that deletes what it is given must not be called with made-up names anywhere else.

use super::command::Asked;
use super::result::{ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::json;
use crate::scope::{Risk, validate_program};
use crate::text::one_line;
use aporia_sandbox::{ExecOutcome, ExecStatus, IsolationLevel, IsolationMode, exec_in_with_cancel};
use aporia_store::Json;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

/// The program that makes the inputs and calls the function.
const DRIVER: &str = include_str!("try_inputs.py");
const INPUTS: u64 = 1_000;
/// What the calls of one version may take, and the whole process with its start.
const SECONDS: u64 = 10;
const TIMEOUT_MS: u64 = 60_000;
/// Fewer inputs than this say nothing, and mean that the example had nothing in it.
const FEWEST: usize = 20;
/// Kinds of difference that are shown.
const KINDS: usize = 5;
/// What the report and the change check know a result by.
pub(crate) const NAME: &str = "try_inputs";

/// Register the tool.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(TryInputs {
        meta: ToolMeta::new(
            NAME,
            "After you changed a Python function: call the original and the changed one with 1000 inputs made from an example, and see which results differ. Do this before you finish. Give an example of what was wrong and one that was right before, because near that one nothing should change.",
            r#"{"type":"object","properties":{"file":{"type":"string","minLength":1,"description":"the Python file, relative to the workspace"},"function":{"type":"string","minLength":1,"description":"its name in that file"},"examples":{"type":"array","items":{"type":"string"},"minItems":1,"maxItems":20,"description":"arguments as in a call, only literals: \"[5, 3, 5], limit=2\""},"python":{"type":"string","description":"the approved program that runs it; default python3"}},"required":["file","function","examples"],"additionalProperties":false}"#,
            Risk::Execute,
            8 * 1024,
        ),
    }))
}

struct TryInputs {
    meta: ToolMeta,
}

fn wrong(reason: impl Into<String>) -> ToolFailure {
    ToolFailure::new(ErrorClass::InvalidArguments, reason)
}

impl Tool for TryInputs {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = json::fields(arguments).expect("validated object");
        let file = crate::check::workspace_path(json::string(fields, "file")?);
        let function = json::string(fields, "function")?;
        let examples = json::string_array(fields, "examples")?;
        let permits = |name: &str| {
            context
                .scope()
                .is_some_and(|scope| scope.permits_exec(name))
        };
        // What the project's environment and Windows call it, when only that was approved.
        let usual = if !permits("python3") && permits("python") {
            "python"
        } else {
            "python3"
        };
        let python = json::optional_string(fields, "python")?.unwrap_or(usual);
        validate_program(python).map_err(ToolFailure::from)?;
        if !permits(python) {
            return Err(ToolFailure::new(
                ErrorClass::Denied,
                format!("`{python}` is not in the approved scope; ask for it to be approved"),
            ));
        }
        let is_python = Path::new(&file)
            .extension()
            .is_some_and(|ending| ending.eq_ignore_ascii_case("py"));
        if !is_python {
            return Err(wrong(format!(
                "`{file}` is not a Python file, and only Python functions can be tried so far"
            )));
        }
        super::files::refuse_credentials(context, &file)?;
        if !context
            .sandbox()
            .resolve(&file)
            .is_ok_and(|path| path.is_file())
        {
            return Err(ToolFailure::new(
                ErrorClass::NotFound,
                format!("`{file}` is not a file of the workspace"),
            ));
        }
        let Some(original) = context.original_copy() else {
            return Err(ToolFailure::new(
                ErrorClass::Unsupported,
                "there is nothing to compare with: no file of the project has been changed, or this session does not run commands on the original files",
            ));
        };
        let order = Json::object(vec![
            ("file", Json::text(&file)),
            ("function", Json::text(function)),
            (
                "examples",
                Json::Arr(examples.iter().map(Json::text).collect()),
            ),
            ("inputs", Json::count(INPUTS)),
            ("seconds", Json::count(SECONDS)),
            // Fixed: the same call gives the same inputs, today and when somebody repeats it.
            ("seed", Json::text(format!("{file}:{function}"))),
        ]);
        let asked = Asked {
            argv: vec![
                python.to_string(),
                "-c".to_string(),
                DRIVER.to_string(),
                order.to_compact(),
            ],
            environment: vec![
                ("PYTHONHASHSEED".to_string(), "0".to_string()),
                ("PYTHONDONTWRITEBYTECODE".to_string(), "1".to_string()),
            ],
            timeout_ms: context.within_the_session(TIMEOUT_MS),
            output_limit: 4 * 1024 * 1024,
        };
        let workspace = context.sandbox().root().to_path_buf();
        let before = called(context, &asked, &original, "the original", &file)?;
        let now = called(context, &asked, &workspace, "the changed", &file)?;
        let found = Comparison::of(&before, &now);
        let name = format!("`{function}` in `{file}`");
        if found.compared < FEWEST {
            return Err(wrong(format!(
                "only {} inputs could be compared for {name}: {}. Give an example with something in it to vary, such as a list with three different items",
                found.compared,
                found.why_few()
            )));
        }
        let text = found.text(&name, function, examples.len());
        Ok(ToolOutput {
            text,
            data: Json::object(vec![
                ("compared", Json::count(found.compared as u64)),
                ("differ", Json::count(found.differ as u64)),
                ("kinds", Json::count(found.kinds.len() as u64)),
            ]),
            artifacts: Vec::new(),
        })
    }
}

/// One version's answers, by the number of the input.
type Answers = BTreeMap<u64, Json>;

/// Run the driver where the files are the ones of `place`.
fn called(
    context: &ToolContext,
    asked: &Asked,
    place: &Path,
    which: &str,
    file: &str,
) -> Result<Answers, ToolFailure> {
    let mut spec = asked.spec(context, place)?;
    let Some(policy) = &mut spec.isolation else {
        return Err(ToolFailure::new(
            ErrorClass::Unsupported,
            "a function is called with made-up inputs only inside the sandbox, and this session has none",
        ));
    };
    policy.mode = IsolationMode::Enforce;
    policy.read_write.retain(|path| path != place);
    policy.read_only.push(place.to_path_buf());
    let outcome = exec_in_with_cancel(place, &spec, Some(context.cancel_flag()));
    answers(&outcome, which, file)
}

fn answers(outcome: &ExecOutcome, which: &str, file: &str) -> Result<Answers, ToolFailure> {
    let failed = |class, reason: String| Err(ToolFailure::new(class, reason));
    match &outcome.status {
        ExecStatus::LaunchFailed(reason) => {
            return failed(
                ErrorClass::Unsupported,
                format!(
                    "a function is called with made-up inputs only inside the full sandbox, which could not be had: {reason}"
                ),
            );
        }
        ExecStatus::Cancelled => {
            return failed(ErrorClass::Cancelled, "it was cancelled".to_string());
        }
        // What was answered until then counts.
        ExecStatus::Completed | ExecStatus::Timeout => {}
    }
    if outcome.isolation.level != IsolationLevel::Enforced {
        return failed(
            ErrorClass::Unsupported,
            "the full sandbox was not in force".to_string(),
        );
    }
    let mut found = Answers::new();
    for line in outcome.stdout.text.lines() {
        // The last line may be cut off, and what a function writes past Python may stand between.
        let Ok(line) = Json::parse(line) else {
            continue;
        };
        let Some(fields) = json::fields(&line) else {
            continue;
        };
        if let Ok(problem) = json::string(fields, "problem") {
            let said = json::optional_string(fields, "said")
                .ok()
                .flatten()
                .unwrap_or_default();
            return Err(match problem {
                "example" => wrong(
                    "an example is not the arguments of a call made of literals, such as `[5, 3, 5], limit=2`",
                ),
                "function" => ToolFailure::new(
                    ErrorClass::NotFound,
                    format!("{which} `{file}` has no such function: {}", one_line(said)),
                ),
                "kind" => wrong(format!(
                    "in {which} `{file}` that is a {said}, and not a function that can be called and returns"
                )),
                _ => ToolFailure::new(
                    ErrorClass::Execution,
                    format!("{which} `{file}` could not be imported: {}", one_line(said)),
                ),
            });
        }
        if let Ok(at) = json::u64_value(fields, "i") {
            found.insert(at, line);
        }
    }
    if found.is_empty() {
        let said = crate::check::telling_line(&outcome.stderr.text);
        return failed(
            ErrorClass::Execution,
            format!(
                "{which} `{file}` gave no answer: it {} {said}",
                outcome.ended_by()
            ),
        );
    }
    Ok(found)
}

/// One input on which the two versions differ.
struct Difference {
    input: String,
    /// Its length, or how far it is from an example that gives the same as before.
    size: u64,
    before: String,
    now: String,
}

/// Which differences are shown first. A result can only have been broken where there was one, and near an example
/// that still gives the same, nothing was meant to change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    /// The old version gave a result, and the example this input was made from gives the same as before.
    NearTheSame,
    /// The old version gave a result.
    WasAResult,
    /// It raised an error, and now there is a result.
    WasAnError,
    /// An error before and another one now.
    TwoErrors,
}

/// The differences that are alike.
struct Kind {
    rank: Rank,
    what: String,
    size: usize,
    /// The shortest one, or the one nearest to its example.
    example: Difference,
}

struct Comparison {
    compared: usize,
    differ: usize,
    /// Calls that did not end in time in one version or the other.
    slow: usize,
    /// Inputs for which a version did not even agree with itself.
    unsteady: usize,
    /// By rank, and the largest first.
    kinds: Vec<Kind>,
}

impl Comparison {
    fn of(before: &Answers, now: &Answers) -> Self {
        let mut found = Self {
            compared: 0,
            differ: 0,
            slow: 0,
            unsteady: 0,
            kinds: Vec::new(),
        };
        // The examples have the first numbers, and each input names the one it comes from.
        let kept = |source: u64| -> bool {
            let (Some(old), Some(new)) = (
                before.get(&source).and_then(json::fields),
                now.get(&source).and_then(json::fields),
            ) else {
                return false;
            };
            json::field(old, "r").is_some() && what_happened(old, new).is_none()
        };
        let mut kinds: BTreeMap<(Rank, String, String, String), Kind> = BTreeMap::new();
        for (at, old) in before {
            let Some(new) = now.get(at) else { continue };
            let (Some(old), Some(new)) = (json::fields(old), json::fields(new)) else {
                continue;
            };
            let is = |fields: &json::Fields, name: &str| {
                json::field(fields, name).and_then(Json::as_bool) == Some(true)
            };
            if is(old, "slow") != is(new, "slow") || is(old, "slow") {
                found.slow += 1;
                continue;
            }
            if !is(old, "steady") || !is(new, "steady") {
                found.unsteady += 1;
                continue;
            }
            found.compared += 1;
            let Some(what) = what_happened(old, new) else {
                continue;
            };
            found.differ += 1;
            let failed = |fields| json::field(fields, "e").is_some();
            let rank = match (failed(old), failed(new)) {
                (true, true) => Rank::TwoErrors,
                (true, false) => Rank::WasAnError,
                _ if json::u64_value(new, "f").is_ok_and(kept) => Rank::NearTheSame,
                _ => Rank::WasAResult,
            };
            let word = |fields: &json::Fields, name: &str| {
                json::string(fields, name).unwrap_or_default().to_string()
            };
            let difference = Difference {
                input: word(new, "x"),
                size: json::u64_value(new, if rank == Rank::NearTheSame { "d" } else { "l" })
                    .unwrap_or(u64::MAX),
                before: word(old, "s"),
                now: word(new, "s"),
            };
            let key = (rank, what.clone(), word(old, "p"), word(new, "p"));
            if let Some(kind) = kinds.get_mut(&key) {
                kind.size += 1;
                if difference.size < kind.example.size {
                    kind.example = difference;
                }
            } else {
                kinds.insert(
                    key,
                    Kind {
                        rank,
                        what,
                        size: 1,
                        example: difference,
                    },
                );
            }
        }
        found.kinds = kinds.into_values().collect();
        found
            .kinds
            .sort_by_key(|kind| (kind.rank, std::cmp::Reverse(kind.size)));
        found
    }

    fn why_few(&self) -> String {
        if self.slow + self.unsteady == 0 {
            "no more could be made from what you gave".to_string()
        } else {
            self.left_out()
        }
    }

    /// The inputs that count for nothing, and why.
    fn left_out(&self) -> String {
        let mut parts = Vec::new();
        if self.slow > 0 {
            parts.push(format!("{} did not end in time", self.slow));
        }
        if self.unsteady > 0 {
            parts.push(format!(
                "{} gave another result when called again",
                self.unsteady
            ));
        }
        parts.join(", ")
    }

    /// For the model, the record and the person. The first line is what the report shows as a heading.
    fn text(&self, name: &str, function: &str, examples: usize) -> String {
        let mut text = String::new();
        let from = if examples == 1 {
            "one example".to_string()
        } else {
            format!("{examples} examples")
        };
        if self.differ == 0 {
            let _ = writeln!(
                text,
                "{name}: none of {} inputs made from {from} gives another result than with the original files",
                self.compared
            );
            let _ = writeln!(
                text,
                "So fewer than {} of inputs like these do (95% confidence). Inputs of a kind that no example has were not tried.",
                share(self.compared)
            );
        } else {
            let _ = writeln!(
                text,
                "{name}: {} of {} inputs made from {from} give another result than with the original files, in {}",
                self.differ,
                self.compared,
                if self.kinds.len() == 1 {
                    "one way".to_string()
                } else {
                    format!("{} ways", self.kinds.len())
                }
            );
            for kind in self.kinds.iter().take(KINDS) {
                let example = &kind.example;
                let _ = writeln!(
                    text,
                    "- {} times {}{}, for example {function}({}): `{}` before, `{}` now",
                    kind.size,
                    kind.what,
                    if kind.rank == Rank::NearTheSame {
                        " near an example that gives the same as before"
                    } else {
                        ""
                    },
                    one_line(&example.input),
                    one_line(&example.before),
                    one_line(&example.now)
                );
            }
            if let Some(more) = self.kinds.get(KINDS..).filter(|more| !more.is_empty()) {
                let _ = writeln!(
                    text,
                    "- and {} times in {} other ways",
                    more.iter().map(|kind| kind.size).sum::<usize>(),
                    more.len()
                );
            }
            text.push_str(
                "A difference is not a mistake, but each of these has to be one that is wanted.\n",
            );
        }
        if self.slow + self.unsteady > 0 {
            let _ = writeln!(text, "Not counted: {}.", self.left_out());
        }
        text
    }
}

/// The rule of three: nothing in `count` trials means fewer than three in `count`.
fn share(count: usize) -> String {
    #[allow(clippy::cast_precision_loss)] // at most a thousand
    let percent = 300.0 / count as f64;
    format!("{percent:.1}%")
}

/// What became of a result, in words, or `None` when a caller sees the same.
fn what_happened(old: &json::Fields, new: &json::Fields) -> Option<String> {
    let word = |fields, name| json::optional_string(fields, name).ok().flatten();
    let same = |name| word(old, name) == word(new, name);
    if same("r") && same("a") && same("o") && same("t") {
        return None;
    }
    Some(match (word(old, "e"), word(new, "e")) {
        (None, Some(now)) => format!("an error ({now})"),
        (Some(before), None) => format!("a result and no longer an error ({before})"),
        (Some(before), Some(now)) if before != now => {
            format!("another error ({now}, and not {before})")
        }
        _ if !same("t") => format!(
            "another type ({}, and not {})",
            word(new, "t").unwrap_or_default(),
            word(old, "t").unwrap_or_default()
        ),
        _ if !same("r") => value_changed(old, new),
        _ if !same("a") => "the same result, but its arguments are changed differently".to_string(),
        _ => "the same result, but it prints something else".to_string(),
    })
}

/// How two results of the same type differ.
fn value_changed(old: &json::Fields, new: &json::Fields) -> String {
    let size = |fields| json::u64_value(fields, "n").ok();
    let value = |fields| json::field(fields, "v").and_then(Json::as_f64);
    let what = match (size(old), size(new), value(old), value(new)) {
        (Some(before), Some(now), ..) if now > before => "a longer result",
        (Some(before), Some(now), ..) if now < before => "a shorter result",
        (Some(_), Some(_), ..) if json::string(old, "b").ok() == json::string(new, "b").ok() => {
            "the same in another order"
        }
        (Some(_), ..) => "another content of the same length",
        (.., Some(before), Some(now)) if now > before => "a larger number",
        (.., Some(before), Some(now)) if now < before => "a smaller number",
        _ => "another value",
    };
    what.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answers(lines: &[&str]) -> Answers {
        lines
            .iter()
            .map(|line| {
                let line = Json::parse(line).expect("JSON");
                let at = json::u64_value(json::fields(&line).expect("object"), "i").expect("i");
                (at, line)
            })
            .collect()
    }

    fn list(at: u64, input: &str, result: &str, sorted: &str, length: u64, path: &str) -> String {
        format!(
            r#"{{"i":{at},"f":9,"x":"{input}","l":{},"steady":true,"p":"{path}","t":"list","r":"{result}","s":"{result}","n":{length},"b":"{sorted}","a":"a","o":"o"}}"#,
            input.len()
        )
    }

    #[test]
    fn differences_are_grouped_and_the_shortest_of_each_kind_is_shown() {
        let before = [
            list(0, "[5, 3, 5]", "35", "35", 2, "p"),
            list(1, "[1, 1]", "1", "1", 1, "p"),
            list(2, "[2, 1]", "12", "12", 2, "p"),
            list(3, "[7]", "7", "7", 1, "p"),
        ];
        let now = [
            list(0, "[5, 3, 5]", "355", "355", 3, "q"),
            list(1, "[1, 1]", "11", "11", 2, "q"),
            list(2, "[2, 1]", "21", "12", 2, "q"),
            r#"{"i":3,"x":"[7]","l":3,"steady":true,"p":"q","e":"IndexError","r":"e","s":"raises IndexError","a":"a","o":"o"}"#.to_string(),
        ];
        let found = Comparison::of(
            &answers(&before.each_ref().map(String::as_str)),
            &answers(&now.each_ref().map(String::as_str)),
        );
        assert_eq!((found.compared, found.differ), (4, 4));
        let text = found.text("`unique` in `d.py`", "unique", 1);
        assert!(
            text.starts_with("`unique` in `d.py`: 4 of 4 inputs made from one example give another result than with the original files, in 3 ways\n- 2 times a longer result, for example unique([1, 1]): `1` before, `11` now\n"),
            "{text}"
        );
        assert!(
            text.contains("the same in another order, for example unique([2, 1])"),
            "{text}"
        );
        assert!(text.contains("1 times an error (IndexError)"), "{text}");
    }

    /// Live run 32: `.851` was to become 851,000 microseconds, and `.000123` stopped being 123. The wanted
    /// differences are many, and errors that became other errors are more; neither may come first.
    #[test]
    fn what_changed_near_an_example_that_stayed_the_same_comes_first() {
        let line = |at: u64, from: u64, input: &str, far: u64, result: &str| {
            let error = if result.ends_with("Error") {
                format!(r#""e":"{result}","#)
            } else {
                r#""t":"datetime","#.to_string()
            };
            format!(
                r#"{{"i":{at},"f":{from},"x":"{input}","l":{},"d":{far},"steady":true,"p":"p",{error}"r":"{result}","s":"{result}","a":"a","o":"o"}}"#,
                input.len()
            )
        };
        let both = |now: [&str; 6]| {
            let inputs = [
                (0, ".851", 0),
                (1, ".123456", 0),
                (0, ".8", 2000),
                (1, ".1", 5005),
                (1, ".000123", 6),
                (0, "x", 9),
            ];
            let lines: Vec<String> = inputs
                .iter()
                .zip(now)
                .enumerate()
                .map(|(at, ((from, input, far), result))| {
                    line(at as u64, *from, input, *far, result)
                })
                .collect();
            answers(&lines.iter().map(String::as_str).collect::<Vec<_>>())
        };
        let found = Comparison::of(
            &both(["851", "123456", "8", "1", "123", "TypeError"]),
            &both([
                "851000",
                "123456",
                "800000",
                "100000",
                "123000",
                "ValueError",
            ]),
        );
        let ranks: Vec<Rank> = found.kinds.iter().map(|kind| kind.rank).collect();
        assert_eq!(
            ranks,
            [Rank::NearTheSame, Rank::WasAResult, Rank::TwoErrors]
        );
        let text = found.text("`isoparse` in `t.py`", "isoparse", 2);
        assert!(
            text.contains("- 2 times another value near an example that gives the same as before, for example isoparse(.000123): `123` before, `123000` now"),
            "{text}"
        );
    }

    #[test]
    fn a_slow_or_unsteady_call_counts_for_nothing_and_is_mentioned() {
        let slow = r#"{"i":0,"slow":true}"#;
        let steady = list(0, "[1]", "1", "1", 1, "p");
        let shaky = list(1, "[2]", "2", "2", 1, "p").replace("true", "false");
        let found = Comparison::of(&answers(&[&steady, &shaky]), &answers(&[slow, &shaky]));
        assert_eq!((found.compared, found.slow, found.unsteady), (0, 1, 1));
        assert_eq!(
            found.why_few(),
            "1 did not end in time, 1 gave another result when called again"
        );
    }

    #[test]
    fn nothing_found_is_said_with_what_it_is_worth() {
        let lines: Vec<String> = (0..1000)
            .map(|at| list(at, "[1]", "1", "1", 1, "p"))
            .collect();
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let found = Comparison::of(&answers(&lines), &answers(&lines));
        let text = found.text("`f` in `d.py`", "f", 2);
        assert!(
            text.contains("none of 1000 inputs made from 2 examples"),
            "{text}"
        );
        assert!(
            text.contains("fewer than 0.3% of inputs like these"),
            "{text}"
        );
    }
}
