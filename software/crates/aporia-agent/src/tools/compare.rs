//! What a command does with the original files, next to what it did with the changed ones (`before`).

use super::ToolContext;
use super::command::excerpt;
use crate::check::telling_line;
use aporia_sandbox::{
    Captured, ExecOutcome, ExecSpec, ExecStatus, IsolationLevel, exec_in_with_cancel,
};
use std::path::Path;

/// What a result's line about it starts with; the change check and the report know it by this.
pub(crate) const MARK: &str = "with the original files: ";
/// A command that took longer is not run again.
const LONGEST_MS: u64 = 20_000;
/// What a run with the original files may take. The first may have to build what the workspace has built.
const TIMEOUT_MS: u64 = 60_000;
/// The most of the differing lines that is shown.
const SHOWN: usize = 2 * 1024;
/// Finding what differs takes the square of this.
const MOST_LINES: usize = 2_000;

/// How the two runs compare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Compared {
    Same,
    /// The original ended in another way: how, and the line of its output that says the most.
    Ended(String, String),
    /// Lines of the output that differ, `-` from the original and `+` from now.
    Output(String),
}

impl Compared {
    /// For the model, and for the record.
    pub fn text(&self) -> String {
        match self {
            Self::Same => format!(
                "{MARK}the same output and the same exit status, so this run does not show an effect of your change"
            ),
            Self::Ended(how, said) if said.is_empty() => format!("{MARK}this command {how}"),
            Self::Ended(how, said) => format!("{MARK}this command {how}: {said}"),
            Self::Output(lines) => format!(
                "{MARK}the output differs (`-` original, `+` now); make sure that you want every difference\n{lines}"
            ),
        }
    }
}

/// What the text of a completed command says about the original files: `Compared::text` read back, because the
/// text is what the record keeps.
fn said(text: &str) -> Option<&str> {
    // The host's own lines come before what the program wrote, or, for a failure, in brackets after it.
    let own = ["\nstdout:\n", "\nstderr:\n"]
        .iter()
        .filter_map(|start| text.find(start))
        .min()
        .map_or(text, |end| &text[..end]);
    own.split_once(&format!("\n{MARK}"))
        .or_else(|| text.rsplit_once(&format!("\n[{MARK}")))
        .map(|(_, said)| said)
}

/// The lines that differ, when the output did.
pub(crate) fn differing(text: &str) -> Vec<String> {
    let Some(lines) = said(text).filter(|said| said.starts_with("the output differs")) else {
        return Vec::new();
    };
    lines
        .trim_end_matches(']')
        .lines()
        .skip(1)
        .take_while(|line| {
            line.starts_with("- ") || line.starts_with("+ ") || line.starts_with('(')
        })
        .map(str::to_string)
        .collect()
}

/// The same in a few words, for the change check.
pub(crate) fn in_short(text: &str) -> Option<String> {
    let said = said(text)?;
    Some(if said.starts_with("the same output") {
        "the same".to_string()
    } else if said.starts_with("the output differs") {
        "other output".to_string()
    } else {
        let ended = said.strip_prefix("this command ")?;
        let end = ended.find([':', '\n', ']']).unwrap_or(ended.len());
        ended[..end].to_string()
    })
}

/// Run `spec` again in `copy`, where the files are the original ones, and compare it with `now`.
/// `spec` is built for the copy. `None` when that says nothing: the run was too long, was not in the full
/// box, was stopped, or its output is another one each time.
pub(crate) fn compare(
    context: &ToolContext,
    copy: &Path,
    directory: &Path,
    spec: &ExecSpec,
    now: &ExecOutcome,
) -> Option<Compared> {
    if !conclusive(now) || now.duration_ms > LONGEST_MS {
        return None;
    }
    let again = || {
        let spec = spec
            .clone()
            .with_timeout(context.within_the_session(TIMEOUT_MS));
        let outcome = exec_in_with_cancel(directory, &spec, Some(context.cancel_flag()));
        conclusive(&outcome).then_some(outcome)
    };
    let first = again()?;
    let place = (copy.to_str()?, context.sandbox().root().to_str()?);
    if first.exit_code != now.exit_code || first.signal != now.signal {
        // Once more, so that a test that fails now and then is not taken for an effect.
        let second = again()?;
        return (second.exit_code == first.exit_code && second.signal == first.signal).then(|| {
            let said = if second.exit_code == Some(0) {
                String::new()
            } else {
                telling_line(&format!("it ended:\n{}", excerpt(&second))).replace(place.0, place.1)
            };
            Compared::Ended(second.ended_by(), said)
        });
    }
    // Test runners report on stdout while builds talk on stderr, which says what was built and not what
    // the program does; so stderr counts only when there is nothing else.
    let quiet = now.stdout.text.trim().is_empty() && first.stdout.text.trim().is_empty();
    let lines = |outcome: &ExecOutcome| -> Vec<String> {
        let stream: &Captured = if quiet {
            &outcome.stderr
        } else {
            &outcome.stdout
        };
        let mut lines: Vec<String> = stream
            .text
            .replace(place.0, place.1)
            .lines()
            .map(steady)
            .collect();
        order_tests(&mut lines);
        lines
    };
    let (mut new, mut old) = (lines(now), lines(&first));
    if new == old {
        return Some(Compared::Same);
    }
    if new.len().max(old.len()) > MOST_LINES {
        return None;
    }
    let mut other = lines(&again()?);
    if other != old && sorted(&other) == sorted(&old) {
        // The same lines in another order, so the order says nothing. One that stays may be what the program is
        // about, and a change of it is shown.
        for lines in [&mut new, &mut old, &mut other] {
            lines.sort_unstable();
        }
        if new == old {
            return Some(Compared::Same);
        }
    }
    let shifting = shifting(&old, &other)?;
    let settle = |lines: Vec<String>| -> Vec<String> {
        lines
            .into_iter()
            .map(|line| {
                let hit = shifting.iter().find(|(start, end)| {
                    line.len() >= start.len() + end.len()
                        && line.starts_with(start.as_str())
                        && line.ends_with(end.as_str())
                });
                hit.map_or(line, |(start, end)| format!("{start}…{end}"))
            })
            .collect()
    };
    let (new, old) = (settle(new), settle(old));
    if new == old {
        return Some(Compared::Same);
    }
    let diff = crate::diff::unified_file_diff(
        "output",
        Some(&(old.join("\n") + "\n")),
        Some(&(new.join("\n") + "\n")),
    );
    let mut changed: Vec<String> = diff
        .lines()
        .skip(2)
        .filter_map(|line| {
            let sign = line.chars().next().filter(|c| matches!(c, '-' | '+'))?;
            Some(format!("{sign} {}", crate::text::one_line(&line[1..])))
        })
        .collect();
    let mut size = 0;
    let all = changed.len();
    changed.retain(|line| {
        size += line.len() + 1;
        size <= SHOWN
    });
    if changed.len() < all {
        changed.push(format!("({} more lines differ)", all - changed.len()));
    }
    Some(Compared::Output(changed.join("\n")))
}

fn sorted(lines: &[String]) -> Vec<&String> {
    let mut sorted: Vec<&String> = lines.iter().collect();
    sorted.sort_unstable();
    sorted
}

/// Put the results of Rust tests, which end in another order each time, in one order: every run of lines such as
/// `test name ... ok`.
fn order_tests(lines: &mut [String]) {
    let is_test = |line: &String| line.starts_with("test ") && line.contains(" ... ");
    for tests in lines.chunk_by_mut(|one, next| is_test(one) && is_test(next)) {
        tests.sort_unstable();
    }
}

/// Whether the run ended by itself, inside the full box: anything less may have had effects outside, which
/// a second run would repeat.
fn conclusive(outcome: &ExecOutcome) -> bool {
    matches!(outcome.status, ExecStatus::Completed)
        && outcome.isolation.level == IsolationLevel::Enforced
}

/// The lines that differ between two runs of the same files, each as what it starts and ends with. `None`
/// when the runs do not have the same number of lines, or two lines have less than half in common: nothing can
/// then be matched up.
fn shifting(one: &[String], other: &[String]) -> Option<Vec<(String, String)>> {
    if one.len() != other.len() {
        return None;
    }
    let mut found = Vec::new();
    for (a, b) in one.iter().zip(other).filter(|(a, b)| a != b) {
        let start: String = a
            .chars()
            .zip(b.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a)
            .collect();
        let end: String = a[start.len()..]
            .chars()
            .rev()
            .zip(b[start.len()..].chars().rev())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        // Two random words can begin with the same letter, which says nothing about a third.
        if (start.len() + end.len()) * 2 < a.len().max(b.len()) {
            return None;
        }
        // Two readings of a clock share their first digits, and a third need not.
        let number = |c: char| c.is_ascii_digit() || c == '.';
        let (start, end) = (
            start.trim_end_matches(number),
            end.trim_start_matches(number),
        );
        if start.is_empty() && end.is_empty() {
            return None;
        }
        found.push((start.to_string(), end.to_string()));
    }
    Some(found)
}

/// `line` without the time a test runner says it took, which may happen to be the same twice: the number in
/// `in 0.03s`, `in 12 ms`, `duration_ms 1.7`. A time that a program prints otherwise stays.
fn steady(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some((at, words)) = [" in ", "duration_ms "]
        .iter()
        .filter_map(|words| rest.find(words).map(|at| (at + words.len(), *words)))
        .min()
    {
        let (head, tail) = rest.split_at(at);
        out.push_str(head);
        let digits = tail
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(tail.len());
        let unit = tail[digits..].trim_start();
        let is_time = digits > 0
            && (words == "duration_ms "
                || ["s", "ms", "seconds"].iter().any(|name| {
                    unit.strip_prefix(name)
                        .is_some_and(|after| !after.starts_with(|c: char| c.is_alphanumeric()))
                }));
        if is_time {
            out.push('…');
            rest = &tail[digits..];
        } else {
            rest = tail;
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    #[test]
    fn the_time_a_test_runner_took_is_left_out_and_a_time_a_program_prints_is_not() {
        assert_eq!(
            steady("==== 4 passed in 0.03s ===="),
            "==== 4 passed in …s ===="
        );
        assert_eq!(steady("ok; finished in 1.20s"), "ok; finished in …s");
        assert_eq!(steady("# duration_ms 61.2"), "# duration_ms …");
        assert_eq!(
            steady("Ran 3 tests in 12 ms, 1 in 4 failed"),
            "Ran 3 tests in … ms, 1 in 4 failed"
        );
        for line in ["1.09 seconds", "arrives in 3 steps", "in 5s", "a in b in "] {
            assert_eq!(steady(line), line);
        }
    }

    #[test]
    fn what_the_record_keeps_is_read_back_and_a_programs_own_words_are_not() {
        let ended = Compared::Ended("exited 1".into(), "AssertionError: 1.12 != 1.13".into());
        let output = Compared::Output("- 1.09 seconds\n+ 1.1 seconds".into());
        for (compared, short) in [
            (Compared::Same, "the same"),
            (output, "other output"),
            (ended, "exited 1"),
            (
                Compared::Ended("exited 0".into(), String::new()),
                "exited 0",
            ),
        ] {
            let text = compared.text();
            let good = format!(
                "`x` exited 0 in 3 ms\nlimits: -\n{text}\nstdout:\n{MARK}this command flew\n"
            );
            assert_eq!(in_short(&good).as_deref(), Some(short));
            let bad = format!("`x` exited 1: boom\nstdout:\nred\n[{text}]");
            assert_eq!(in_short(&bad).as_deref(), Some(short));
            let lines: &[&str] = if short == "other output" {
                &["- 1.09 seconds", "+ 1.1 seconds"]
            } else {
                &[]
            };
            assert_eq!(differing(&good), lines);
            assert_eq!(differing(&bad), lines);
        }
        let faked = format!("`x` exited 0 in 3 ms\nstdout:\n{MARK}this command flew\n");
        assert_eq!(in_short(&faked), None);
        assert_eq!(in_short("`x` exited 1: boom"), None);
    }

    #[test]
    fn the_results_of_rust_tests_are_put_in_order_and_nothing_else_is() {
        let mut said = lines(
            "z\ny\ntest b ... ok\ntest c ... FAILED\ntest a ... ok\ntest result: ok\ntest d ... ok\na\ntest a ... ok",
        );
        order_tests(&mut said);
        assert_eq!(
            said,
            lines(
                "z\ny\ntest a ... ok\ntest b ... ok\ntest c ... FAILED\ntest result: ok\ntest d ... ok\na\ntest a ... ok"
            )
        );
    }

    #[test]
    fn a_line_that_varies_by_itself_is_known_by_its_ends() {
        let ends = |one: &str, other: &str| shifting(&lines(one), &lines(other));
        let pair = |start: &str, end: &str| (start.to_string(), end.to_string());
        assert_eq!(
            ends("pid 12 up\nsame\nß: äa", "pid 975 up\nsame\nß: äé"),
            Some(vec![pair("pid ", " up"), pair("ß: ä", "")])
        );
        assert_eq!(ends("same", "same"), Some(Vec::new()));
        // A clock: the digits the two happen to share are not part of what stays.
        assert_eq!(
            ends("at 1798199 done", "at 1798255 done"),
            Some(vec![pair("at ", " done")])
        );
        // What one has twice as often as the other is not counted for both ends.
        assert_eq!(ends("aa", "aaa"), Some(vec![pair("aa", "")]));
        for (one, other) in [
            ("pid 12 up\nmore", "pid 12 up"),
            ("12", "97"),
            ("1798199", "1798255"),
            // Random words that begin with the same letter.
            ("a81f03c2", "a7be9d10"),
        ] {
            assert_eq!(ends(one, other), None, "{one} {other}");
        }
    }
}
