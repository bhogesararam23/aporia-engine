//! Showing text somebody else wrote.
//!
//! A plan, a finding and a tool's output come from a model or from a file in the project. Printed as they
//! are, an escape sequence can hide the lines after it and a line break can add lines that look like the
//! host's own.

/// Whether a character changes how the text around it is shown instead of being shown itself:
/// the control characters, and the marks that reorder or hide text.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}

/// `text` as one line, with every hidden character spelled out (`\n`, `\u{1b}`).
#[must_use]
pub fn one_line(text: &str) -> String {
    spelled(text, |_| false)
}

/// `text` with every hidden character spelled out, except those `keep` accepts.
#[must_use]
pub fn spelled(text: &str, keep: impl Fn(char) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if is_hidden(c) && !keep(c) {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

/// The beginning and the end of `text` in about `limit` bytes, cut at line breaks where there are any, with a
/// line between them that says how much is missing. The end gets twice as much: that is where a program
/// says how it went. `total` is how long the text really was, which is more than `text` when it was cut before.
#[must_use]
pub fn ends(text: &str, total: u64, limit: usize) -> String {
    let text = text.trim_end();
    if text.len() <= limit {
        return text.to_string();
    }
    let mut head = limit / 3;
    while !text.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = text.len() - (limit - limit / 3);
    while !text.is_char_boundary(tail) {
        tail += 1;
    }
    let head = text[..head]
        .rfind('\n')
        .filter(|end| *end > 0)
        .unwrap_or(head);
    let tail = text[tail..].find('\n').map_or(tail, |end| tail + end + 1);
    let missing = total
        .max(text.len() as u64)
        .saturating_sub((head + text.len() - tail) as u64);
    format!(
        "{}\n[about {missing} bytes not shown]\n{}",
        &text[..head],
        &text[tail..]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_output_keeps_its_beginning_and_more_of_its_end() {
        let lines: Vec<String> = (0..1000).map(|n| format!("line {n}")).collect();
        let text = lines.join("\n") + "\n";
        let shown = ends(&text, text.len() as u64, 300);
        assert!(shown.len() < 340, "{}", shown.len());
        let (head, tail) = shown.split_once("\n[about ").expect("a gap");
        assert!(head.starts_with("line 0\nline 1\n"), "{head}");
        assert!(tail.ends_with("\nline 998\nline 999"), "{tail}");
        assert!(tail.len() > head.len());
        // Whole lines on both sides of the gap.
        for line in shown.lines().filter(|line| !line.starts_with('[')) {
            assert!(text.contains(&format!("{line}\n")), "{line}");
        }
        assert_eq!(ends("short\n", 6, 300), "short");
        // One long line of characters that no byte count falls between.
        let wide = "\u{20ac}".repeat(500);
        assert!(ends(&wide, 1500, 100).contains("bytes not shown"));
    }

    #[test]
    fn a_field_is_one_line_and_cannot_drive_the_terminal() {
        assert_eq!(
            one_line("a\nscope: none\r\u{1b}[8m"),
            "a\\nscope: none\\r\\u{1b}[8m"
        );
        assert_eq!(one_line("\u{202e}txt\u{9b}2J"), "\\u{202e}txt\\u{9b}2J");
        assert_eq!(one_line("Größe → 日本 ≤ 1e-3"), "Größe → 日本 ≤ 1e-3");
    }
}
