//! What reaches the person's terminal.
//!
//! A plan, a finding and a tool's output are text somebody else wrote: a model, or a file in the project.
//! Printed as they are, an escape sequence in one can hide the lines after it and a line break can add
//! lines that look like the host's own. Both matter most at the approval prompt, which is where a person
//! decides what may run, so nothing foreign is printed there without passing through here.

pub use aporia_agent::text::one_line as line;
use aporia_agent::text::spelled;
use std::io::Write;

/// A writer that spells out every hidden character except line breaks and tabs. The commands that print
/// a record write through it, so a field nobody thought of cannot drive the terminal either.
pub struct Plain<'a> {
    inner: &'a mut dyn Write,
}

impl<'a> Plain<'a> {
    pub fn new(inner: &'a mut dyn Write) -> Self {
        Self { inner }
    }
}

impl Write for Plain<'_> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn write_all(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        // `write!` hands over whole string pieces, so a character is never split between two calls.
        let text = String::from_utf8_lossy(bytes);
        self.inner
            .write_all(spelled(&text, |c| matches!(c, '\n' | '\t')).as_bytes())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_writer_keeps_the_layout_and_nothing_else() {
        let mut out: Vec<u8> = Vec::new();
        let foreign = "\u{1b}]0;x\u{7} é";
        write!(Plain::new(&mut out), "a\tb\n{foreign}\n").unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "a\tb\n\\u{1b}]0;x\\u{7} é\n"
        );
    }
}
