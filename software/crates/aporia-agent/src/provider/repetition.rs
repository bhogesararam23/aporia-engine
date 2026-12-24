//! Notices that a reply has begun to repeat itself.
//!
//! A small model can fall into a loop: in live run 29 one `write_file` went on for 31 minutes with
//! `const data40 = [[1640995200000, …`, `const data41 = …` until the model's window was full. The numbers
//! change from round to round, so comparing whole lines does not find it, and a limit on the length that
//! leaves room for an honest file comes too late.
//!
//! What is measured: every run of digits counts as one digit, and each 16 bytes of the reply either
//! occurred in it before or did not. A loop is a stretch of [`STRETCH`] bytes of which at least
//! [`PER_MILLE`] in a thousand did. That reply reaches it after 6 384 of its 11 816 bytes. Of 554 source files
//! that people wrote (this repository, Python's standard library, npm packages; the first 60 KB of each)
//! none does, and the nearest, a table of character widths, has 935 in a thousand. Long tables of numbers
//! do reach it, and a model should write a program for those.

use std::collections::{HashSet, VecDeque};

const SHINGLE: usize = 16;
/// How many bytes in a row are judged.
const STRETCH: usize = 4096;
/// How many in a thousand of them must have occurred before.
const PER_MILLE: usize = 980;

/// The reply so far, as far as repetition is concerned.
#[derive(Debug, Default)]
pub struct Repetition {
    /// The last [`SHINGLE`] bytes, the newest lowest.
    shingle: u128,
    fed: usize,
    after_digit: bool,
    seen: HashSet<u128>,
    /// For each of the last [`STRETCH`] positions, whether its shingle had occurred before.
    recent: VecDeque<bool>,
    repeated: usize,
}

impl Repetition {
    /// Take the next piece of the reply; true once it is a loop.
    pub fn feed(&mut self, text: &str) -> bool {
        for byte in text.bytes() {
            let digit = byte.is_ascii_digit();
            if digit && self.after_digit {
                continue;
            }
            self.after_digit = digit;
            self.shingle = (self.shingle << 8) | u128::from(if digit { b'0' } else { byte });
            self.fed += 1;
            if self.fed < SHINGLE {
                continue;
            }
            let repeated = !self.seen.insert(self.shingle);
            self.recent.push_back(repeated);
            self.repeated += usize::from(repeated);
            if self.recent.len() > STRETCH && self.recent.pop_front() == Some(true) {
                self.repeated -= 1;
            }
            if self.recent.len() == STRETCH && self.repeated * 1000 >= STRETCH * PER_MILLE {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    /// Where a loop is noticed in `text`, fed in pieces of a few bytes as a model writes it.
    fn noticed(text: &str) -> Option<usize> {
        let mut repetition = Repetition::default();
        let mut at = 0;
        for piece in text.chars().collect::<Vec<_>>().chunks(4) {
            let piece: String = piece.iter().collect();
            at += piece.len();
            if repetition.feed(&piece) {
                return Some(at);
            }
        }
        None
    }

    #[test]
    fn a_loop_whose_numbers_change_is_noticed() {
        let mut text = "const { slope } = require('./slope');\n".to_string();
        for n in 1..400 {
            let _ = writeln!(
                text,
                "// Test {n}\nconst data{n} = [[1640995{n}000, {n}], [1640995{n}999, {n}]];"
            );
        }
        let at = noticed(&text).expect("a loop");
        assert!(at < 8 * 1024, "noticed only after {at} bytes");
    }

    #[test]
    fn the_same_words_over_and_over_are_noticed() {
        assert!(noticed(&"I will now run the test again. ".repeat(400)).is_some());
    }

    #[test]
    fn files_that_people_wrote_are_not_loops() {
        // This crate's own sources, tests included: their tests are the most alike things in them.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut looked_at = 0;
        for directory in ["src", "src/tools", "src/provider", "tests"] {
            for entry in std::fs::read_dir(root.join(directory)).expect("directory") {
                let path = entry.expect("entry").path();
                if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).expect("source");
                    assert_eq!(noticed(&text), None, "{}", path.display());
                    looked_at += 1;
                }
            }
        }
        assert!(looked_at > 40);
    }

    #[test]
    fn the_reply_of_live_run_29_is_noticed_long_before_its_end() {
        let journal = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../documentation/evidence/live-model/qwen3-30b-run29/journal.jsonl");
        let journal = std::fs::read_to_string(journal).expect("the record");
        let mut lengths = Vec::new();
        for line in journal.lines() {
            let event = aporia_store::Json::parse(line).expect("json");
            let mut texts = Vec::new();
            arguments(&event, &mut texts);
            for text in texts {
                match noticed(&text) {
                    Some(at) => {
                        assert!(at * 100 < text.len() * 55, "{at} of {}", text.len());
                        lengths.push(text.len());
                    }
                    None => assert!(text.len() < 5_000, "{} bytes not noticed", text.len()),
                }
            }
        }
        assert!(!lengths.is_empty(), "the runaway reply is in the record");
        assert!(lengths.iter().all(|length| *length > 10_000), "{lengths:?}");
    }

    fn arguments(value: &aporia_store::Json, out: &mut Vec<String>) {
        if let Some(fields) = crate::json::fields(value) {
            for (name, value) in fields {
                match value.as_str() {
                    Some(text) if name.as_str() == "arguments" => out.push(text.to_string()),
                    _ => arguments(value, out),
                }
            }
        } else if let Some(items) = value.as_array() {
            for item in items {
                arguments(item, out);
            }
        }
    }
}
