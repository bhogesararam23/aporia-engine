//! Refusing a command line: what is wrong, the closest thing that would have been right, and where the
//! full help is. The help itself is not printed, because sixty lines of it push the one sentence that
//! matters off the screen.

use std::io::Write;

/// Say why `command` refused its arguments.
pub fn refuse(err: &mut dyn Write, command: &str, reason: &str) {
    let _ = writeln!(err, "{command}: {reason}\nusage: see `{command} --help`");
}

/// `unknown flag`, with the flag of `usage` that was probably meant.
#[must_use]
pub fn unknown_flag(word: &str, usage: &str) -> String {
    let known = usage
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|token| token.starts_with("--") && token.len() > 2);
    format!("unknown flag `{word}`{}", did_you_mean(word, known))
}

/// `; did you mean ...?` when one of `known` is close to `word`, else nothing.
#[must_use]
pub fn did_you_mean<'a>(word: &str, known: impl Iterator<Item = &'a str>) -> String {
    // Two slips in a long word, one in a short one: more than that is a different word.
    let allowed = if word.chars().count() > 5 { 2 } else { 1 };
    known
        .map(|candidate| (distance(word, candidate), candidate))
        .filter(|(slips, _)| *slips <= allowed)
        .min()
        .map_or_else(String::new, |(_, candidate)| {
            format!("; did you mean `{candidate}`?")
        })
}

/// The number of letters to add, drop or change to turn one word into the other.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = diagonal + usize::from(x != *y);
            diagonal = row[j + 1];
            row[j + 1] = change.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slip_is_recognised_and_a_different_word_is_not() {
        let commands = ["run", "report", "agent", "demo"];
        assert_eq!(
            did_you_mean("agnt", commands.into_iter()),
            "; did you mean `agent`?"
        );
        assert_eq!(did_you_mean("fly", commands.into_iter()), "");
        let usage = "  --objective TEXT\n  --allow-exec PROGRAM  see --allow-host\n";
        assert!(unknown_flag("--objetive", usage).contains("`--objective`"));
        assert!(unknown_flag("--allow-exe", usage).contains("`--allow-exec`"));
        assert_eq!(unknown_flag("--zzz", usage), "unknown flag `--zzz`");
    }
}
