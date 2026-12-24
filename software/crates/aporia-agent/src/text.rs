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

#[cfg(test)]
mod tests {
    use super::*;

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
