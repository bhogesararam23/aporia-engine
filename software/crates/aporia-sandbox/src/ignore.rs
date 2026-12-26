//! A project's own list of what the agent must not see (#220): `.aporiaignore` in its root.
//!
//! One name or path a line, `*` for any part of a name, `/` at the end for a directory, `#` for a comment. A
//! line without another `/` names a file at any depth, any other line is a path from the root. Capitals and small
//! letters are the same, because on many systems they are the same file. It can only take away. What looks like
//! a pattern of another tool and is none here is refused, because a line that is misunderstood is a leak.

use std::path::Path;

/// The name of the list.
pub const IGNORE_FILE: &str = ".aporiaignore";

#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
    number: usize,
    written: String,
    /// The parts of the path, in small letters.
    parts: Vec<String>,
    anywhere: bool,
    directory: bool,
}

/// What the project says must stay out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IgnoreList {
    lines: Vec<Line>,
    exists: bool,
}

impl IgnoreList {
    /// The list of the project at `root`, which is empty when it has none.
    ///
    /// # Errors
    /// The list cannot be read, or a line of it is not understood.
    pub fn of(root: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(root.join(IGNORE_FILE)) {
            Ok(text) => Self::parse(&text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(format!("{IGNORE_FILE} cannot be read: {error}")),
        }
    }

    fn parse(text: &str) -> Result<Self, String> {
        let mut lines = Vec::new();
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let written = line.trim();
            if written.is_empty() || written.starts_with('#') {
                continue;
            }
            let number = index + 1;
            let not = |what: &str| {
                Err(format!(
                    "line {number} of {IGNORE_FILE}, `{written}`, {what}. It takes a name or a path, `*` for any part of a name, and `/` at the end for a directory"
                ))
            };
            if written.starts_with('!') {
                return not("wants to put something back, and the list only takes away");
            }
            if written.contains('\\') {
                return not("has a `\\`");
            }
            let bare = written.strip_suffix('/').unwrap_or(written);
            let parts: Vec<String> = bare
                .strip_prefix('/')
                .unwrap_or(bare)
                .split('/')
                .map(str::to_lowercase)
                .collect();
            if parts
                .iter()
                .any(|part| part.is_empty() || part == ".." || part == "." || part.contains("**"))
            {
                return not("is not understood");
            }
            lines.push(Line {
                number,
                written: written.to_string(),
                anywhere: !bare.contains('/'),
                directory: written.ends_with('/'),
                parts,
            });
        }
        Ok(Self {
            lines,
            exists: true,
        })
    }

    /// The line that names `path`, or a directory that it is in. `path` is relative to the root, with `/`.
    #[must_use]
    pub fn names(&self, path: &str, is_directory: bool) -> Option<&str> {
        let found = self.line(path, is_directory);
        found.map(|line| line.written.as_str()).or_else(|| {
            (self.exists && path.eq_ignore_ascii_case(IGNORE_FILE)).then_some(IGNORE_FILE)
        })
    }

    fn line(&self, path: &str, is_directory: bool) -> Option<&Line> {
        let lower = path.to_lowercase();
        let parts: Vec<&str> = lower
            .split('/')
            .filter(|part| !part.is_empty() && *part != ".")
            .collect();
        self.lines.iter().find(|line| {
            (1..=parts.len()).any(|end| {
                (!line.directory || end < parts.len() || is_directory) && line.fits(&parts[..end])
            })
        })
    }

    /// Whether the project has a list.
    #[must_use]
    pub const fn exists(&self) -> bool {
        self.exists
    }

    /// The lines that name none of `paths`, in words for a person.
    pub(crate) fn idle<'a>(&self, paths: impl Iterator<Item = &'a (String, bool)>) -> Vec<String> {
        let mut used = std::collections::BTreeSet::new();
        for (path, is_directory) in paths {
            // Not only the first line that fits: two lines may name the same file.
            for line in &self.lines {
                let alone = Self {
                    lines: vec![line.clone()],
                    exists: true,
                };
                if alone.line(path, *is_directory).is_some() {
                    used.insert(line.number);
                }
            }
        }
        self.lines
            .iter()
            .filter(|line| !used.contains(&line.number))
            .map(|line| format!("`{}` (line {})", line.written, line.number))
            .collect()
    }
}

impl Line {
    /// Whether the line names exactly this path, and not something in it.
    fn fits(&self, path: &[&str]) -> bool {
        if self.anywhere {
            return path.last().is_some_and(|name| fits(&self.parts[0], name));
        }
        self.parts.len() == path.len()
            && self
                .parts
                .iter()
                .zip(path)
                .all(|(pattern, name)| fits(pattern, name))
    }
}

/// Whether `name` is `pattern`, in which `*` stands for any part.
fn fits(pattern: &str, name: &str) -> bool {
    let mut pieces = pattern.split('*');
    let first = pieces.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let mut pieces: Vec<&str> = pieces.collect();
    let Some(last) = pieces.pop() else {
        return rest.is_empty();
    };
    for piece in pieces {
        let Some(at) = rest.find(piece) else {
            return false;
        };
        rest = &rest[at + piece.len()..];
    }
    rest.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_names_a_file_a_path_or_a_directory_and_what_is_in_it() {
        let list = IgnoreList::parse(
            "\u{feff}# who is ill\r\npatients.csv\r\n\n*.sql.gz\nraw/\nconfig/customer-*.toml\n/top.txt\nab*ab\n",
        )
        .expect("list");
        for (path, is_directory) in [
            ("patients.csv", false),
            ("a/b/Patients.CSV", false),
            ("patients.csv/inside", false),
            ("dump.sql.gz", false),
            ("raw", true),
            ("a/raw/x/y.bin", false),
            ("config/customer-7.toml", false),
            ("./top.txt", false),
            ("abab", false),
            (".aporiaignore", false),
        ] {
            assert!(list.names(path, is_directory).is_some(), "{path}");
        }
        for (path, is_directory) in [
            ("patients.csv.md", false),
            ("dump.sql", false),
            ("raw", false),
            ("drawings/x", false),
            ("a/config/customer-7.toml", false),
            ("config/a/customer-7.toml", false),
            ("a/top.txt", false),
            ("ab", false),
        ] {
            assert_eq!(list.names(path, is_directory), None, "{path}");
        }
        assert_eq!(IgnoreList::default().names(IGNORE_FILE, false), None);
    }

    #[test]
    fn a_line_that_would_be_misunderstood_is_refused() {
        for line in ["!keep.csv", "a\\b", "data/**/x", "../x", "/", "a//b"] {
            let refused = IgnoreList::parse(&format!("fine\n{line}\n")).expect_err(line);
            assert!(refused.contains("line 2 of .aporiaignore"), "{refused}");
        }
    }

    #[test]
    fn a_line_that_names_nothing_is_told_from_one_that_does() {
        let list = IgnoreList::parse("a.csv\nb.csv\n*.csv\nraw/\n").expect("list");
        let seen = [("x/a.csv".to_string(), false), ("raw".to_string(), true)];
        assert_eq!(list.idle(seen.iter()), ["`b.csv` (line 2)"]);
    }
}
