//! Names a write took away that something still uses.
//!
//! A model that rewrites a whole file from memory drops what it did not think about: the first live change
//! (#87, run 15) replaced three functions by one, and the experiment that imports the other two stopped
//! at its import. The file was there to read and the uses were there to search, so the host says so in the
//! result of the write, before anything is run.
//!
//! This is advice from a scan of lines, not an analysis: it knows the shape of a top-level definition in
//! Python, JavaScript/TypeScript and Rust, looks for the name as a whole word in files of the same
//! language, and never refuses anything.

use std::collections::BTreeSet;
use std::path::Path;

/// Files looked at, and the largest one read, when looking for uses.
const MAX_FILES: usize = 2_000;
const MAX_BYTES: u64 = 512 * 1024;
/// Names reported for one write, and places shown for each.
const MAX_NAMES: usize = 8;
const MAX_PLACES: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Language {
    Python,
    Script,
    Rust,
}

fn language(path: &Path) -> Option<Language> {
    match path.extension()?.to_str()? {
        "py" => Some(Language::Python),
        "js" | "mjs" | "cjs" | "ts" | "jsx" | "tsx" => Some(Language::Script),
        "rs" => Some(Language::Rust),
        _ => None,
    }
}

pub(crate) fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// The names defined at the top level of `text` (lines that start in the first column).
fn definitions(text: &str, language: Language) -> BTreeSet<String> {
    let (modifiers, keywords): (&[&str], &[&str]) = match language {
        Language::Python => (&["async"], &["def", "class"]),
        Language::Script => (
            &["export", "default", "async"],
            &["function", "function*", "class", "const", "let", "var"],
        ),
        Language::Rust => (
            &["pub", "pub(crate)", "pub(super)", "async", "unsafe"],
            &[
                "fn", "struct", "enum", "trait", "const", "static", "type", "mod",
            ],
        ),
    };
    let mut names = BTreeSet::new();
    for line in text.lines() {
        if line.starts_with(char::is_whitespace) {
            continue;
        }
        // What a script imports it does not define, whatever keyword stands in front.
        if language == Language::Script && (line.contains("require(") || line.contains("import(")) {
            continue;
        }
        if language == Language::Script
            && let Some(taken_apart) = destructured(line)
        {
            names.extend(taken_apart);
            continue;
        }
        let mut words = line.split_whitespace().peekable();
        while words.next_if(|word| modifiers.contains(word)).is_some() {}
        let Some(first) = words.next() else { continue };
        let named = if keywords.contains(&first) {
            // `const fn name`: the keyword's own keyword is not the name.
            words.find(|word| !keywords.contains(word) && *word != "mut")
        } else if language == Language::Python && words.next() == Some("=") {
            Some(first)
        } else {
            None
        };
        let name: String = named
            .unwrap_or_default()
            .chars()
            .take_while(|c| is_word(*c))
            .collect();
        if !name.is_empty() {
            names.insert(name);
        }
    }
    names
}

/// The names of `const { a, b: c } = value` or `const [a, b] = value` on one line, or `None` for any other line.
fn destructured(line: &str) -> Option<Vec<String>> {
    let line = line.strip_prefix("export ").unwrap_or(line);
    let pattern = ["const", "let", "var"]
        .iter()
        .find_map(|keyword| line.strip_prefix(keyword))?
        .trim_start();
    let inside = pattern.strip_prefix(['{', '['])?.split(['}', ']']).next()?;
    let name = |part: &str| -> String {
        // `b: c` names `c`, `d = 1` names `d`, `...rest` names `rest`.
        let part = part.rsplit(':').next().unwrap_or(part);
        let part = part.trim().trim_start_matches("...");
        part.chars().take_while(|c| is_word(*c)).collect()
    };
    Some(
        inside
            .split(',')
            .map(name)
            .filter(|n| !n.is_empty())
            .collect(),
    )
}

pub(crate) fn mentions(line: &str, name: &str) -> bool {
    line.match_indices(name).any(|(at, _)| {
        !line[..at].chars().next_back().is_some_and(is_word)
            && !line[at + name.len()..].chars().next().is_some_and(is_word)
    })
}

/// The files under `root` that are `wanted`, in a stable order.
pub(crate) fn files(root: &Path, wanted: impl Fn(&Path) -> bool) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    let mut seen = 0;
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            seen += 1;
            if seen > MAX_FILES {
                return found;
            }
            // The entry's own type, so a link is neither followed nor read.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                if !aporia_sandbox::is_left_out(&path) {
                    pending.push(path);
                }
            } else if kind.is_file()
                && wanted(&path)
                && entry.metadata().is_ok_and(|meta| meta.len() <= MAX_BYTES)
            {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// A warning naming what `path` no longer defines and the workspace still uses, or `None`. `root` holds
/// the workspace as it is after the write; `before` and `after` are the file's own text.
#[must_use]
pub fn lost_names(root: &Path, path: &str, before: &str, after: &str) -> Option<String> {
    let kind = language(Path::new(path))?;
    let kept = definitions(after, kind);
    let lost: Vec<String> = definitions(before, kind)
        .difference(&kept)
        .cloned()
        .collect();
    if lost.is_empty() {
        return None;
    }
    let mut places: Vec<Vec<String>> = vec![Vec::new(); lost.len()];
    for file in files(root, |path| language(path) == Some(kind)) {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let shown = file
            .strip_prefix(root)
            .unwrap_or(&file)
            .to_string_lossy()
            .replace('\\', "/");
        // A file that defines the name itself does not use this one's.
        let own = definitions(&text, kind);
        for (number, line) in text.lines().enumerate() {
            for (index, name) in lost.iter().enumerate() {
                if own.contains(name) {
                    continue;
                }
                if places[index].len() < MAX_PLACES && mentions(line, name) {
                    places[index].push(format!("{shown}:{}", number + 1));
                }
            }
        }
    }
    let used: Vec<String> = lost
        .iter()
        .zip(&places)
        .filter(|(_, places)| !places.is_empty())
        .take(MAX_NAMES)
        .map(|(name, places)| format!("`{name}` ({})", places.join(", ")))
        .collect();
    (!used.is_empty()).then(|| {
        format!(
            "WARNING: {path} no longer defines names that are still used: {}. Put them back (the diff below shows \
             what was removed), or change the places that use them",
            used.join("; ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(text: &str, kind: Language) -> Vec<String> {
        definitions(text, kind).into_iter().collect()
    }

    #[test]
    fn top_level_definitions_are_found_in_each_language() {
        assert_eq!(
            names(
                "import x\nLIMIT = 3\nasync def go():\n    inner = 1\nclass Rule(Base):\n    def method(self): pass\ndef f(a): pass\nif LIMIT == 3:\n",
                Language::Python
            ),
            ["LIMIT", "Rule", "f", "go"]
        );
        assert_eq!(
            names(
                "export async function run(a) {}\nconst mean = (v) => v;\n  const inner = 1;\nexport default class Pipe {}\nmodule.exports = { mean };\n",
                Language::Script
            ),
            ["Pipe", "mean", "run"]
        );
        assert_eq!(
            names(
                "pub fn median(v: &[f64]) -> f64 {\npub(crate) const fn two() -> u8 { 2 }\nstruct Window<T>(T);\n    fn method() {}\nuse x;\n",
                Language::Rust
            ),
            ["Window", "median", "two"]
        );
    }

    #[test]
    fn a_script_defines_what_it_takes_apart_and_not_what_it_imports() {
        assert_eq!(
            names(
                "const f = require('./f');\nconst { g } = require('./g');\nconst h = await import('./h');\nconst { a, b: c, d = 1, ...rest } = options;\nexport const [x, y] = pair;\nlet plain = 1;\n",
                Language::Script
            ),
            ["a", "c", "d", "plain", "rest", "x", "y"]
        );
    }

    #[test]
    fn a_file_with_a_definition_of_its_own_does_not_use_the_one_that_went() {
        // Live run 29 was warned that its script no longer defined a function that the package's bundle has.
        let root = std::env::temp_dir().join(format!("aporia-symbols-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("directory");
        std::fs::write(root.join("bundle.js"), "function mean(x) {}\nmean([1]);\n").expect("file");
        let lost = |uses: &str| {
            std::fs::write(root.join("user.js"), uses).expect("file");
            lost_names(
                &root,
                "a.js",
                "function mean(x) {}\n",
                "function sum(x) {}\n",
            )
        };
        assert_eq!(lost("sum([1]);\n"), None);
        let warning = lost("import { mean } from './a.js';\n").expect("a real use");
        assert!(
            warning.contains("user.js:1") && !warning.contains("bundle.js"),
            "{warning}"
        );
        std::fs::remove_dir_all(&root).expect("cleaned");
    }

    #[test]
    fn a_name_is_a_whole_word() {
        assert!(mentions("from rule import integrate, x", "integrate"));
        assert!(mentions("integrate(a)", "integrate"));
        assert!(!mentions("reintegrate(a)", "integrate"));
        assert!(!mentions("integrate_all(a)", "integrate"));
    }
}
