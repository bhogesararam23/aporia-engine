//! What the model read (#172): each file it opened and which of its lines it was shown, counted by the host.
//!
//! Agents that are told to read everything often do not, and say nothing of it (arXiv:2609.20812). In live run 35
//! a model changed a function against the README, which it had never opened. Both can be seen here.
//!
//! The account is made from the texts that the reading tools gave, so a resume rebuilds it from the journal. Line
//! numbers are those at the time of the read: an edit in between moves them, and that is not followed.

use crate::check::{net_changed, workspace_path};
use crate::investigation::FileChange;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// How many files the report names.
const NAMED: usize = 40;

/// What was shown of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Shown {
    /// First and last line of each piece, in order, none touching the next.
    pieces: Vec<(u64, u64)>,
    /// How many lines the file had when it was last read; none is known for one over 1 MiB.
    total: Option<u64>,
}

impl Shown {
    fn add(&mut self, first: u64, last: u64) {
        if first == 0 || last < first {
            return;
        }
        self.pieces.push((first, last));
        self.pieces.sort_unstable();
        let mut joined: Vec<(u64, u64)> = Vec::new();
        for (first, last) in std::mem::take(&mut self.pieces) {
            match joined.last_mut() {
                Some(before) if first <= before.1 + 1 => before.1 = before.1.max(last),
                _ => joined.push((first, last)),
            }
        }
        self.pieces = joined;
    }

    fn lines(&self) -> u64 {
        let all: u64 = self
            .pieces
            .iter()
            .map(|(first, last)| last - first + 1)
            .sum();
        self.total.map_or(all, |total| all.min(total))
    }

    fn whole(&self) -> bool {
        self.total == Some(self.lines())
    }

    fn describe(&self) -> String {
        match self.total {
            Some(_) if self.whole() => "all of it".to_string(),
            Some(total) => format!("{} of {total} lines", self.lines()),
            None => format!("the first {} lines of a file over 1 MiB", self.lines()),
        }
    }
}

/// The files the model opened, by their path in the workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    files: BTreeMap<String, Shown>,
}

impl Reading {
    /// A tool call completed. Only the two tools that read a file count.
    pub fn completed(&mut self, tool: &str, arguments: &str, text: &str) {
        let Some(part) = (match tool {
            "read_file" => from_the_start(text),
            "read_file_range" => note(text),
            _ => return,
        }) else {
            return;
        };
        let Ok(arguments) = aporia_store::Json::parse(arguments) else {
            return;
        };
        let path = crate::json::fields(&arguments)
            .and_then(|fields| crate::json::string(fields, "path").ok());
        if let Some(path) = path {
            let file = self.files.entry(workspace_path(path)).or_default();
            file.total = part.total;
            file.add(part.first, part.last);
        }
    }

    /// The changed files of the project that were not read to their end, one line each. A file that the model made
    /// itself is not among them.
    #[must_use]
    pub fn changed_unread(&self, changes: &[FileChange]) -> String {
        let mut out = String::new();
        for path in existing(changes) {
            match self.files.get(&path) {
                Some(shown) if shown.whole() => {}
                Some(shown) => {
                    let _ = writeln!(
                        out,
                        "- `{path}`: changed, and the model read {}",
                        shown.describe()
                    );
                }
                None => {
                    let _ = writeln!(out, "- `{path}`: changed, and never opened to read");
                }
            }
        }
        out
    }

    /// The account for the report: what was changed first, then what was read in part, then the rest.
    #[must_use]
    pub fn describe(&self, changes: &[FileChange]) -> String {
        let changed = existing(changes);
        let mut out = self.changed_unread(changes);
        let mut rest: Vec<(&String, &Shown)> = self
            .files
            .iter()
            .filter(|(path, shown)| shown.whole() || !changed.contains(path))
            .collect();
        rest.sort_by_key(|(path, shown)| (shown.whole(), !changed.contains(path)));
        for (path, shown) in rest.iter().take(NAMED) {
            let mark = if changed.contains(path) {
                " (changed)"
            } else {
                ""
            };
            let _ = writeln!(out, "- `{path}`{mark}: {}", shown.describe());
        }
        if rest.len() > NAMED {
            let _ = writeln!(out, "- and {} more files", rest.len() - NAMED);
        }
        if out.is_empty() {
            out.push_str("No file was opened to read.\n");
        }
        out
    }
}

/// The changed files that were there before.
fn existing(changes: &[FileChange]) -> Vec<String> {
    net_changed(changes)
        .into_iter()
        .filter(|change| change.before.is_some())
        .map(|change| workspace_path(&change.path))
        .collect()
}

/// A piece of a file: its lines, and how many the file has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Part {
    first: u64,
    last: u64,
    total: Option<u64>,
}

/// The closing line of the host, `[lines 3 to 9 of 40...]`. The lines of a range are numbered and those of a whole
/// file are counted in bytes, so that no file can write this line itself.
fn note(text: &str) -> Option<Part> {
    let words = text
        .trim_end()
        .lines()
        .next_back()?
        .strip_prefix("[lines ")?;
    let mut words = words.split([' ', ']', ';']);
    let first = words.next()?.parse().ok()?;
    let last = words.nth(1)?.parse().ok()?;
    let total = words.nth(1)?.parse().ok()?;
    Some(Part {
        first,
        last,
        total: Some(total),
    })
}

/// What `read_file` showed: `path (120 bytes, sha256 ...):`, that many bytes, and a closing line if there is more.
fn from_the_start(text: &str) -> Option<Part> {
    let (head, body) = text.split_once("):\n")?;
    let bytes: usize = head
        .rsplit_once(" bytes, sha256 ")?
        .0
        .rsplit_once('(')?
        .1
        .parse()
        .ok()?;
    // More than the file's bytes: the closing line, or characters put in the place of bytes that are none.
    if body.len() > bytes
        && let Some((shown, last)) = body.rsplit_once("\n[")
    {
        if last.starts_with("this is the start, ") {
            let last = shown.lines().count() as u64;
            return Some(Part {
                first: 1,
                last,
                total: None,
            });
        }
        if let Some(mut part) = note(body) {
            // More follows, and yet the last line was shown: it was cut.
            if Some(part.last) == part.total {
                part.last -= 1;
            }
            return Some(part);
        }
    }
    let last = body.lines().count() as u64;
    Some(Part {
        first: 1,
        last,
        total: Some(last),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::investigation::ChangeKind;

    fn change(path: &str, before: Option<&str>, after: Option<&str>) -> FileChange {
        FileChange {
            path: path.to_string(),
            kind: ChangeKind::Modified,
            before: before.map(String::from),
            after: after.map(String::from),
        }
    }

    fn read(reading: &mut Reading, tool: &str, path: &str, text: &str) {
        reading.completed(tool, &format!(r#"{{"path":"{path}"}}"#), text);
    }

    #[test]
    fn pieces_that_touch_are_one_and_no_line_counts_twice() {
        let mut reading = Reading::default();
        read(
            &mut reading,
            "read_file_range",
            "./a.py",
            "10: x\n[lines 10 to 20 of 40]\n",
        );
        read(
            &mut reading,
            "read_file_range",
            "a.py",
            "15: x\n[lines 15 to 30 of 40; this is all]\n",
        );
        read(
            &mut reading,
            "read_file_range",
            "a.py",
            "1: x\n[lines 1 to 2 of 40]\n",
        );
        assert_eq!(reading.describe(&[]), "- `a.py`: 23 of 40 lines\n");
        read(
            &mut reading,
            "read_file_range",
            "a.py",
            "3: x\n[lines 3 to 9 of 40]\n",
        );
        read(
            &mut reading,
            "read_file_range",
            "a.py",
            "31: x\n[lines 31 to 40 of 40]\n",
        );
        assert_eq!(reading.describe(&[]), "- `a.py`: all of it\n");
        // An empty page adds nothing, and other tools do not read.
        read(
            &mut reading,
            "read_file_range",
            "b.py",
            "(end of file: `b.py` has 3 lines)\n",
        );
        read(
            &mut reading,
            "search_text",
            "c.py",
            "1: x\n[lines 1 to 1 of 1]\n",
        );
        assert_eq!(reading.files.len(), 1);
    }

    #[test]
    fn a_file_cannot_say_that_it_was_read() {
        let mut reading = Reading::default();
        // It ends with a line like the host's own; the number of bytes says that it is the file's.
        let forged = "x\n[lines 1 to 9 of 9]\n";
        let text = format!("a.txt ({} bytes, sha256 00):\n{forged}", forged.len());
        read(&mut reading, "read_file", "a.txt", &text);
        let cut = "b.txt (4 bytes, sha256 00):\nx\ny\n\n[lines 1 to 2 of 9 shown; read_file_range reads on]";
        read(&mut reading, "read_file", "b.txt", cut);
        // Of a single long line only a part was shown.
        read(
            &mut reading,
            "read_file",
            "c.txt",
            "c.txt (1 bytes, sha256 00):\nx\n[lines 1 to 1 of 1 shown; more]",
        );
        read(
            &mut reading,
            "read_file",
            "d.txt",
            "d.txt (2 bytes, sha256 00):\nx\n\n[this is the start, 2 of 9 bytes]",
        );
        assert_eq!(
            reading.describe(&[]),
            "- `b.txt`: 2 of 9 lines\n- `c.txt`: 0 of 1 lines\n- `d.txt`: the first 1 lines of a file over 1 MiB\n- `a.txt`: all of it\n"
        );
        assert_eq!(reading.files["a.txt"].total, Some(2));
    }

    #[test]
    fn what_was_changed_comes_first() {
        let mut reading = Reading::default();
        assert_eq!(reading.describe(&[]), "No file was opened to read.\n");
        read(
            &mut reading,
            "read_file_range",
            "b.py",
            "1: x\n[lines 1 to 2 of 9]\n",
        );
        read(
            &mut reading,
            "read_file_range",
            "whole.py",
            "1: x\n[lines 1 to 1 of 1]\n",
        );
        read(
            &mut reading,
            "read_file_range",
            "z.py",
            "1: x\n[lines 1 to 3 of 9]\n",
        );
        let changes = [
            change("a.py", Some("1"), Some("2")),
            change("whole.py", Some("1"), Some("2")),
            change("z.py", Some("1"), Some("2")),
            change("made.py", None, Some("2")),
            change("back.py", Some("1"), Some("1")),
        ];
        let unread = "- `a.py`: changed, and never opened to read\n- `z.py`: changed, and the model read 3 of 9 lines\n";
        assert_eq!(reading.changed_unread(&changes), unread);
        assert_eq!(
            reading.describe(&changes),
            format!("{unread}- `b.py`: 2 of 9 lines\n- `whole.py` (changed): all of it\n")
        );
    }
}
