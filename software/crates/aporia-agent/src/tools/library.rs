//! `find_theorem`: is it known already?
//!
//! The cheapest proof is the one that exists. Two ways to look: by words, in the sources of the packages that
//! Lake has fetched for the project, and by the statement itself, with Lean's own `exact?`. Both look on
//! this computer and nowhere else, because a question can say what somebody is working on. What is found
//! by words is shown to Lean before it is named, so no name comes back that does not exist.

use super::lean::{Lean, PROGRAM, plain, project_directory};
use super::result::{ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::json;
use crate::scope::Risk;
use aporia_store::Json;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub(crate) const NAME: &str = "find_theorem";
const OUTPUT_LIMIT: usize = 32 * 1024;
/// So many are shown.
const SHOWN: usize = 15;
const MAX_FILES: usize = 60_000;
/// A header longer than this is cut.
const HEADER: usize = 500;

/// Register the tool.
///
/// # Errors
/// When another tool has the name.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(FindTheorem::new()))
}

struct FindTheorem {
    meta: ToolMeta,
}

impl FindTheorem {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                NAME,
                "Look whether a theorem exists already in the packages of a Lean project, Mathlib for example, before proving it. `words` are looked for in the names and statements of its theorems; `statement` is a closed Lean proposition such as `∀ a b : ℝ, a * b = b * a`, for which Lean's `exact?` looks for a theorem that proves it. Gives names, statements and files. Everything happens on this computer. Needs the approved program `lake`.",
                r#"{"type":"object","properties":{"words":{"type":"array","items":{"type":"string","minLength":1,"maxLength":60},"minItems":1,"maxItems":8,"description":"all of them have to be there, e.g. [\"abs\",\"sub\",\"le\"]"},"statement":{"type":"string","minLength":1,"maxLength":2000},"imports":{"type":"array","items":{"type":"string","minLength":1,"maxLength":200},"maxItems":8,"description":"modules to import; default Mathlib"},"directory":{"type":"string","minLength":1,"description":"where the project's lakefile is, relative to the workspace; default the workspace root"}},"additionalProperties":false}"#,
                Risk::Execute,
                OUTPUT_LIMIT,
            ),
        }
    }
}

/// A theorem as a source file has it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Declared {
    name: String,
    statement: String,
    line: usize,
}

/// The theorems of a Lean file with their full names. Private ones are left out: nobody else can use them.
fn declared(text: &str) -> Vec<Declared> {
    let mut out = Vec::new();
    // The names of the open namespaces, and `None` for a section.
    let mut open: Vec<Option<String>> = Vec::new();
    let mut comment = 0_usize;
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let was = comment;
        comment = (comment + line.matches("/-").count()).saturating_sub(line.matches("-/").count());
        if was > 0 {
            continue;
        }
        let mut words = line.split_whitespace();
        let Some(first) = words.next() else { continue };
        match first {
            "namespace" => open.push(words.next().map(str::to_string)),
            "section" | "mutual" => open.push(None),
            "end" => {
                open.pop();
            }
            _ => {}
        }
        if line.starts_with(char::is_whitespace) {
            continue;
        }
        let Some((private, rest)) = theorem(line) else {
            // `noncomputable section`
            if line.trim_end().ends_with(" section") {
                open.push(None);
            }
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| !c.is_whitespace() && !"({[:".contains(*c))
            .collect();
        if private || !plain(name.trim_start_matches("_root_.")) {
            continue;
        }
        let full = match name.strip_prefix("_root_.") {
            Some(root) => root.to_string(),
            None => {
                let mut parts: Vec<&str> = open.iter().flatten().map(String::as_str).collect();
                parts.push(&name);
                parts.join(".")
            }
        };
        out.push(Declared {
            name: full,
            statement: header(&lines[at..], &name),
            line: at + 1,
        });
    }
    out
}

/// Whether the line begins a theorem, and what stands behind the word.
fn theorem(line: &str) -> Option<(bool, &str)> {
    let mut rest = line;
    let mut private = false;
    loop {
        if let Some(attribute) = rest.strip_prefix("@[") {
            rest = attribute.split_once(']')?.1.trim_start();
            continue;
        }
        let (word, behind) = rest.split_once(' ')?;
        match word {
            "theorem" | "lemma" => return Some((private, behind.trim_start())),
            "protected" | "public" | "nonrec" | "noncomputable" => {}
            "private" => private = true,
            _ => return None,
        }
        rest = behind.trim_start();
    }
}

/// From the name to the `:=` that begins the proof, on one line.
fn header(lines: &[&str], name: &str) -> String {
    let mut out = String::new();
    let mut depth = 0_i32;
    let mut started = false;
    for line in lines.iter().take(40) {
        let mut line = *line;
        if !started {
            line = line.find(name).map_or(line, |at| &line[at..]);
            started = true;
        }
        let line = line.split("--").next().unwrap_or_default();
        if !out.is_empty() {
            if line.trim().is_empty() || line.trim_start().starts_with("| ") {
                break;
            }
            out.push(' ');
        }
        let mut before = ' ';
        for (at, c) in line.trim().char_indices() {
            match c {
                '(' | '[' | '{' | '⟨' => depth += 1,
                ')' | ']' | '}' | '⟩' => depth -= 1,
                '=' if before == ':' && depth <= 0 => {
                    let _ = at;
                    out.pop();
                    return cut(out.trim_end());
                }
                _ => {}
            }
            out.push(c);
            before = c;
        }
        if out.chars().count() > HEADER {
            break;
        }
    }
    cut(out.trim_end())
}

fn cut(text: &str) -> String {
    if text.chars().count() <= HEADER {
        text.to_string()
    } else {
        text.chars().take(HEADER).collect::<String>() + " ..."
    }
}

/// How well a theorem fits, less being better, or `None` when a word is missing. A word in the name counts more than
/// one in the statement, and a short name more than a long one.
fn fit(found: &Declared, words: &[String]) -> Option<usize> {
    let name = found.name.to_lowercase();
    let statement = found.statement.to_lowercase();
    let mut out = name.len();
    for word in words {
        if name.split(['.', '_']).any(|part| part == word) {
            continue;
        }
        out += if name.contains(word.as_str()) {
            10
        } else if statement.contains(word.as_str()) {
            60
        } else {
            return None;
        };
    }
    Some(out)
}

/// The Lean files of the packages, and of the project itself.
fn sources(directory: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let packages = std::fs::read_dir(directory.join(".lake/packages"));
    let mut waiting: Vec<PathBuf> = packages
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    waiting.push(directory.to_path_buf());
    while let Some(path) = waiting.pop() {
        let Ok(entries) = std::fs::read_dir(&path) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type();
            if kind.is_ok_and(|k| k.is_dir()) {
                // Tests and examples of a package are not what a project can import.
                let beside = name.starts_with('.')
                    || [
                        "test",
                        "MathlibTest",
                        "Archive",
                        "Counterexamples",
                        "Cache",
                        "scripts",
                    ]
                    .contains(&name.as_str());
                if !beside {
                    waiting.push(path);
                }
            } else if name.ends_with(".lean") && out.len() < MAX_FILES {
                out.push(path);
            }
        }
    }
    out
}

/// A theorem with the file it is in, relative to its package.
struct Found {
    declared: Declared,
    file: String,
}

fn by_words(directory: &Path, words: &[String]) -> Vec<Found> {
    let words: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let mut all: Vec<(usize, Found)> = Vec::new();
    for path in sources(directory) {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for one in declared(&text) {
            if let Some(fit) = fit(&one, &words) {
                let shown = path.to_string_lossy().replace('\\', "/");
                let file = shown
                    .split_once("/.lake/packages/")
                    .map_or(shown.as_str(), |(_, behind)| behind)
                    .to_string();
                all.push((
                    fit,
                    Found {
                        declared: one,
                        file,
                    },
                ));
            }
        }
    }
    all.sort_by(|a, b| (a.0, &a.1.declared.name).cmp(&(b.0, &b.1.declared.name)));
    let mut names = BTreeSet::new();
    all.into_iter()
        .map(|(_, f)| f)
        .filter(|f| names.insert(f.declared.name.clone()))
        .take(3 * SHOWN)
        .collect()
}

/// The question to Lean: which of these names are there, and what proves this statement.
fn question(imports: &[String], names: &[String], statement: Option<&str>) -> String {
    let mut out = String::new();
    for module in imports {
        let _ = writeln!(out, "import {module}");
    }
    out.push_str("import Lean\nopen Lean Elab Command\n");
    let list: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
    let _ = writeln!(
        out,
        "run_cmd do\n  for n in ([{}] : List String) do\n    let name := n.toName\n    if (← getEnv).contains name then\n      let shown ← liftTermElabM do return (← PrettyPrinter.ppSignature name).fmt.pretty\n      IO.println (\"APORIA \" ++ (Json.arr #[toJson n, toJson shown]).compress)",
        list.join(", ")
    );
    if let Some(statement) = statement {
        let _ = writeln!(out, "\nexample : {statement} := by exact?");
    }
    out
}

/// The names Lean knows, with its own words for what they say.
fn known(output: &str) -> Vec<(String, String)> {
    output
        .lines()
        .filter_map(|l| Json::parse(l.strip_prefix("APORIA ")?).ok())
        .filter_map(|j| {
            let pair = j.as_array()?;
            Some((
                pair.first()?.as_str()?.to_string(),
                pair.get(1)?
                    .as_str()?
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
            ))
        })
        .collect()
}

/// What `exact?` proposes.
fn proposals(output: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = false;
    for line in output.lines() {
        let line = line.trim();
        if let Some((_, behind)) = line.split_once("Try this:") {
            open = behind.trim().is_empty();
            out.push(behind.trim().to_string());
        } else if open || line.starts_with("[apply]") {
            open = false;
            out.push(line.trim_start_matches("[apply]").trim().to_string());
        }
    }
    let mut seen = BTreeSet::new();
    out.retain(|p| p.contains("exact") && seen.insert(p.clone()));
    out
}

impl Tool for FindTheorem {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = json::fields(arguments).expect("validated object");
        let bad = |why: String| ToolFailure::new(ErrorClass::InvalidArguments, why);
        let list = |name: &str| match json::field(fields, name) {
            Some(_) => json::string_array(fields, name),
            None => Ok(Vec::new()),
        };
        let words = list("words")?;
        let mut imports = list("imports")?;
        let statement = json::optional_string(fields, "statement")?;
        if words.is_empty() && statement.is_none() {
            return Err(bad("give `words`, a `statement`, or both".to_string()));
        }
        if let Some(module) = imports.iter().find(|m| !plain(m)) {
            return Err(bad(format!("`{module}` is not the name of a module")));
        }
        let directory = project_directory(context, fields)?;
        let root = context.sandbox().root().to_path_buf();
        super::lean::link_packages(context, &root, &directory);
        if imports.is_empty() && directory.join(".lake/packages/mathlib").is_dir() {
            imports.push("Mathlib".to_string());
        }
        let found = if words.is_empty() {
            Vec::new()
        } else {
            by_words(&directory, &words)
        };
        let names: Vec<String> = found.iter().map(|f| f.declared.name.clone()).collect();
        let lean = Lean {
            theorem: "",
            module: "",
        };
        let answer = lean.answer(
            context,
            &root,
            &directory,
            &question(&imports, &names, statement),
        )?;
        let output = format!("{}\n{}", answer.stdout.text, answer.stderr.text);
        let known = known(&output);
        let mut text = String::new();
        if !words.is_empty() {
            let _ = writeln!(text, "with the words {}:", words.join(", "));
            for (name, says) in known.iter().take(SHOWN) {
                let place = found.iter().find(|f| f.declared.name == *name);
                let place =
                    place.map_or(String::new(), |f| format!("{}:{}", f.file, f.declared.line));
                let _ = writeln!(text, "- {says}\n  {place}");
            }
            if known.is_empty() {
                text.push_str("- none\n");
            }
        }
        let proposals = proposals(&output);
        if let Some(statement) = statement {
            let _ = writeln!(text, "for `{statement}`:");
            for p in &proposals {
                let _ = writeln!(text, "- {p}");
            }
            if proposals.is_empty() {
                let why = output
                    .lines()
                    .find(|l| l.contains("error"))
                    .unwrap_or("no answer");
                let _ = writeln!(
                    text,
                    "- `exact?` found nothing: {}",
                    crate::text::one_line(why)
                );
            }
        }
        if known.is_empty() && proposals.is_empty() {
            text.push_str("Not found is not the same as not there: try other words, or a more general statement.");
        } else {
            text.push_str(
                "These are there already. Say that you found it, and not that you proved it.",
            );
        }
        let data = Json::object(vec![
            (
                "names",
                Json::Arr(known.iter().map(|k| Json::text(&k.0)).collect()),
            ),
            (
                "proposals",
                Json::Arr(proposals.iter().map(Json::text).collect()),
            ),
            ("program", Json::text(PROGRAM)),
        ]);
        Ok(ToolOutput {
            text,
            data,
            artifacts: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "/-\nnamespace NotOpen\n-/\nnamespace Real\n\nvariable {x : ℝ}\n\n/-- text -/\n@[simp] theorem sin_le_one (x : ℝ) : sin x ≤ 1 :=\n  foo\n\nsection\nprotected lemma abs.sub\n    (h : x = 1) :\n    |x| = 1 := by\n  simp\nend\n\nprivate theorem hidden : True := trivial\ntheorem _root_.top (f := 1) : f = 1 := rfl\nend Real\n\nnoncomputable section\ntheorem outside : 1 = 1 := rfl\nend\n  theorem indented : True := trivial\n";

    #[test]
    fn theorems_have_their_full_names() {
        let found = declared(FILE);
        let names: Vec<&str> = found.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["Real.sin_le_one", "Real.abs.sub", "top", "outside"]);
        assert_eq!(found[0].statement, "sin_le_one (x : ℝ) : sin x ≤ 1");
        assert_eq!(found[1].statement, "abs.sub (h : x = 1) : |x| = 1");
        assert_eq!(found[2].statement, "_root_.top (f := 1) : f = 1");
        assert_eq!(found[0].line, 9);
    }

    #[test]
    fn a_word_in_the_name_counts_most() {
        let one = |name: &str, statement: &str| Declared {
            name: name.to_string(),
            statement: statement.to_string(),
            line: 1,
        };
        let words = |all: &[&str]| all.iter().map(|w| (*w).to_string()).collect::<Vec<_>>();
        let named = fit(&one("Real.sin_le_one", ""), &words(&["sin", "one"])).unwrap();
        let said = fit(&one("Real.bound", "sin x ≤ one"), &words(&["sin", "one"])).unwrap();
        assert!(named < said);
        assert_eq!(fit(&one("Real.bound", "x"), &words(&["sin"])), None);
    }

    #[test]
    fn the_answers_of_lean_are_read() {
        let output = "x.lean:9:3: info: Try this:\n  [apply] exact mul_comm a b\nAPORIA [\"mul_comm\",\"mul_comm : a\\n * b\"]\nTry this: exact foo\n";
        assert_eq!(proposals(output), ["exact mul_comm a b", "exact foo"]);
        assert_eq!(
            known(output),
            [("mul_comm".to_string(), "mul_comm : a * b".to_string())]
        );
        let asked = question(
            &["Mathlib".to_string()],
            &["a.b".to_string()],
            Some("1 = 1"),
        );
        assert!(asked.starts_with("import Mathlib\nimport Lean\n") && asked.contains("[\"a.b\"]"));
        assert!(asked.ends_with("example : 1 = 1 := by exact?\n"));
    }
}
