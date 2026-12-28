//! One way to write a model down: indentation, spaces and empty lines, and nothing else.
//!
//! The tokens stay as they are, and so does every gap that means something. `2 m/s` is a speed and `2 m / t` a length
//! divided by `t`, so a space around `*`, `/` and `^` is neither added nor taken away. The result is read again before
//! it is given out: if it did not have the same tokens and the same gaps of that kind, there would be no result.

use crate::lexer::{goes_on, lex};
use crate::span::{Diagnostic, Diagnostics, Source, Span};
use crate::token::{Keyword, Punct, Token, TokenKind};

/// How far a block is moved to the right, and how far a line that goes on.
const BLOCK: usize = 2;
const GOES_ON: usize = 4;

/// Comments behind lines of very different lengths are not lined up.
const FARTHEST: usize = 40;

/// The text in its one form.
///
/// # Errors
/// When the text cannot be read as tokens.
pub fn format(path: &str, text: &str) -> Result<String, Diagnostics> {
    let before = pieces(path, text)?;
    let out = Writer::new(&before).write(text);
    let after = pieces(path, &out)?;
    if same(&before, &after, text, &out) {
        return Ok(out);
    }
    let mut wrong = Diagnostics::new();
    wrong.push(
        Diagnostic::error(
            "this text cannot be put into its one form without changing what it says",
            Span::new(0, 0),
        )
        .with_help("nothing was changed; this is a mistake of the program, please report it"),
    );
    Err(wrong)
}

/// Every token that is written, without the ends of lines. `²` is two tokens and is written once.
fn pieces(path: &str, text: &str) -> Result<Vec<Token>, Diagnostics> {
    let source = Source::new(path, text);
    let mut wrong = Diagnostics::new();
    let tokens = lex(&source, &mut wrong).ok_or(wrong)?;
    let written = tokens.into_iter().filter(|t| !t.span.empty());
    let mut out: Vec<Token> = Vec::new();
    for token in written {
        if out.last().is_none_or(|before| before.span != token.span) {
            out.push(token);
        }
    }
    Ok(out)
}

fn between<'a>(text: &'a str, a: &Token, b: &Token) -> &'a str {
    text.get(a.span.end as usize..b.span.start as usize)
        .unwrap_or("")
}

fn written<'a>(text: &'a str, token: &Token) -> &'a str {
    text.get(token.span.start as usize..token.span.end as usize)
        .unwrap_or("")
}

/// Whether two texts have the same words, and the same gaps where a gap means something.
fn same(before: &[Token], after: &[Token], old: &str, new: &str) -> bool {
    let words = before.len() == after.len()
        && before
            .iter()
            .zip(after)
            .all(|(a, b)| a.kind == b.kind && written(old, a) == written(new, b));
    words
        && before.windows(2).zip(after.windows(2)).all(|(a, b)| {
            !(keeps_its_gap(&a[0].kind) || keeps_its_gap(&a[1].kind))
                || between(old, &a[0], &a[1]).is_empty() == between(new, &b[0], &b[1]).is_empty()
        })
}

fn keeps_its_gap(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Punct(Punct::Star | Punct::Slash | Punct::Caret)
    )
}

/// What stands between two words.
enum Gap<'a> {
    Line,
    /// It goes on to the end of its line.
    Comment(&'a str),
    /// `/* one that has an end */`
    Aside(&'a str),
}

fn gaps(text: &str) -> Vec<Gap<'_>> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        if first == '#' || rest.starts_with("//") {
            let end = rest.find('\n').unwrap_or(rest.len());
            out.push(Gap::Comment(rest[..end].trim_end()));
            rest = &rest[end..];
        } else if rest.starts_with("/*") {
            let (mut depth, mut at) = (0usize, 0usize);
            while at < rest.len() {
                if rest[at..].starts_with("/*") {
                    depth += 1;
                    at += 2;
                } else if rest[at..].starts_with("*/") {
                    depth -= 1;
                    at += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    at += rest[at..].chars().next().map_or(1, char::len_utf8);
                }
            }
            out.push(Gap::Aside(&rest[..at]));
            rest = &rest[at..];
        } else {
            if first == '\n' {
                out.push(Gap::Line);
            }
            rest = &rest[first.len_utf8()..];
        }
    }
    out
}

#[derive(Default)]
struct Line {
    indent: usize,
    code: String,
    comment: String,
    /// An empty line stands before it.
    apart: bool,
}

struct Writer<'a> {
    tokens: &'a [Token],
    lines: Vec<Line>,
    now: Line,
    /// Ends of lines since the last word or comment.
    ends: usize,
    /// For each open `{` whether it is a block, and not a list of values.
    blocks: Vec<bool>,
    brackets: usize,
}

impl<'a> Writer<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens,
            lines: Vec::new(),
            now: Line::default(),
            ends: 0,
            blocks: Vec::new(),
            brackets: 0,
        }
    }

    fn write(mut self, text: &str) -> String {
        let mut from = 0;
        for at in 0..self.tokens.len() {
            let token = &self.tokens[at];
            let gap = text.get(from..token.span.start as usize).unwrap_or("");
            self.gap(gap, Some(&token.kind));
            self.word(at, text);
            from = token.span.end as usize;
        }
        self.gap(text.get(from..).unwrap_or(""), None);
        self.end_of_line();
        self.out()
    }

    /// How far the next line stands to the right.
    fn indent(&self, next: Option<&TokenKind>) -> usize {
        let mut blocks = self.blocks.iter().filter(|b| **b).count();
        if matches!(next, Some(TokenKind::Punct(Punct::RBrace))) {
            blocks = blocks.saturating_sub(1);
        }
        blocks * BLOCK
    }

    fn gap(&mut self, text: &str, next: Option<&TokenKind>) {
        for gap in gaps(text) {
            match gap {
                Gap::Line => {
                    self.end_of_line();
                    self.ends += 1;
                }
                Gap::Comment(words) if self.now.code.is_empty() => {
                    // Before the end of a block it is still a part of it.
                    self.begin(self.indent(None));
                    self.now.code.push_str(words);
                    self.end_of_line();
                }
                Gap::Comment(words) => self.now.comment = words.to_string(),
                Gap::Aside(words) => {
                    if self.now.code.is_empty() {
                        self.begin(self.indent(next));
                    } else {
                        self.now.code.push(' ');
                    }
                    self.now.code.push_str(words);
                }
            }
        }
    }

    fn begin(&mut self, indent: usize) {
        let after_a_block = self.lines.last().is_none_or(|l| l.code.ends_with('{'));
        self.now.apart = self.ends > 1 && !after_a_block;
        self.now.indent = indent;
        self.ends = 0;
    }

    fn end_of_line(&mut self) {
        if !self.now.code.is_empty() {
            self.lines.push(std::mem::take(&mut self.now));
        }
    }

    fn word(&mut self, at: usize, text: &str) {
        let kind = &self.tokens[at].kind;
        let before = at.checked_sub(1).map(|b| &self.tokens[b].kind);
        if self.now.code.is_empty() {
            let closes = matches!(
                kind,
                TokenKind::Punct(Punct::RParen | Punct::RBracket | Punct::RBrace)
            );
            let on = self.brackets > 0
                || goes_on(kind, true)
                || before.is_some_and(|b| goes_on(b, false));
            let further = if on && !closes { GOES_ON } else { 0 };
            self.begin(self.indent(Some(kind)) + further);
            if *kind == TokenKind::Punct(Punct::RBrace) {
                self.now.apart = false;
            }
        } else if self.space(at, text) {
            self.now.code.push(' ');
        }
        self.now.code.push_str(written(text, &self.tokens[at]));
        match kind {
            TokenKind::Punct(Punct::LParen | Punct::LBracket) => self.brackets += 1,
            TokenKind::Punct(Punct::RParen | Punct::RBracket) => {
                self.brackets = self.brackets.saturating_sub(1);
            }
            TokenKind::Punct(Punct::LBrace) => {
                let list = before == Some(&TokenKind::Keyword(Keyword::In));
                self.blocks.push(!list);
            }
            TokenKind::Punct(Punct::RBrace) => {
                self.blocks.pop();
            }
            _ => {}
        }
    }

    /// Whether a minus sign belongs to what follows it, and not between two values.
    fn is_a_sign(&self, at: usize) -> bool {
        let signs = TokenKind::Punct(Punct::Minus);
        self.tokens[at].kind == signs
            && match at.checked_sub(1).map(|b| &self.tokens[b].kind) {
                Some(TokenKind::Number { .. } | TokenKind::Str(_)) => false,
                Some(TokenKind::Ident(word)) => {
                    matches!(
                        word.as_str(),
                        "implies" | "then" | "else" | "if" | "within" | "to"
                    )
                }
                Some(TokenKind::Punct(p)) => !matches!(
                    p,
                    Punct::RParen | Punct::RBracket | Punct::RBrace | Punct::Prime
                ),
                Some(TokenKind::Keyword(word)) => !matches!(word, Keyword::True | Keyword::False),
                _ => true,
            }
    }

    /// Whether there is a gap on either side of the word.
    fn has_room(&self, at: usize, text: &str) -> bool {
        let gap = |a: usize, b: usize| {
            let both = self.tokens.get(a).zip(self.tokens.get(b));
            both.is_some_and(|(a, b)| !between(text, a, b).is_empty())
        };
        at.checked_sub(1).is_some_and(|b| gap(b, at)) || gap(at, at + 1)
    }

    /// Whether a space stands before the word, on the same line as the one before it.
    fn space(&self, at: usize, text: &str) -> bool {
        use Punct::{
            Approx, Colon, Comma, Eq, Equals, Ge, Gt, LBrace, LBracket, LParen, Le, Lt, Minus, Ne,
            Plus, Prime, RBrace, RBracket, RParen, Semi,
        };
        let Some(before) = at.checked_sub(1) else {
            return false;
        };
        let was = !between(text, &self.tokens[before], &self.tokens[at]).is_empty();
        let punct = |at: usize| match &self.tokens[at].kind {
            TokenKind::Punct(p) => Some(*p),
            _ => None,
        };
        let (last, next) = (punct(before), punct(at));
        let in_a_list = self.blocks.last() == Some(&false);
        if keeps_its_gap(&self.tokens[before].kind) || keeps_its_gap(&self.tokens[at].kind) {
            return was;
        }
        match (last, next) {
            (_, Some(RParen | RBracket | Comma | Semi | Prime)) | (Some(LParen | LBracket), _) => {
                false
            }
            (Some(LBrace), _) | (_, Some(RBrace)) => !in_a_list,
            (Some(Comma | Semi), _) => true,
            _ if self.is_a_sign(before) => false,
            (Some(Equals | Eq | Ne | Lt | Le | Gt | Ge | Approx | Colon), _)
            | (_, Some(Equals | Eq | Ne | Lt | Le | Gt | Ge | Approx | Colon | LBrace)) => true,
            (Some(Plus | Minus), _) => self.has_room(before, text),
            (_, Some(Plus | Minus)) if !self.is_a_sign(at) => self.has_room(at, text),
            (_, Some(LParen | LBracket)) => {
                was || matches!(self.tokens[before].kind, TokenKind::Keyword(_))
            }
            _ => was,
        }
    }

    /// Put the lines together, with the comments of neighbours below each other.
    fn out(self) -> String {
        let width = |l: &Line| l.indent + l.code.chars().count();
        let mut out = String::new();
        let mut at = 0;
        while at < self.lines.len() {
            // Lines that belong together: each has a comment, and no empty line stands between them.
            let mut end = at + 1;
            while end < self.lines.len()
                && !self.lines[end].comment.is_empty()
                && !self.lines[at].comment.is_empty()
                && !self.lines[end].apart
            {
                end += 1;
            }
            let group = &self.lines[at..end];
            let widest = group.iter().map(width).max().unwrap_or(0);
            let least = group.iter().map(width).min().unwrap_or(0);
            for line in group {
                if line.apart {
                    out.push('\n');
                }
                out.push_str(&" ".repeat(line.indent));
                out.push_str(&line.code);
                if !line.comment.is_empty() {
                    let room = if widest - least > FARTHEST {
                        0
                    } else {
                        widest - width(line)
                    };
                    out.push_str(&" ".repeat(room + 2));
                    out.push_str(&line.comment);
                }
                out.push('\n');
            }
            at = end;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::format;

    fn formatted(text: &str) -> String {
        let out = format("test.ap", text).expect(text);
        assert_eq!(format("test.ap", &out).unwrap(), out, "twice is not once");
        out
    }

    #[test]
    fn a_model_gets_its_one_form() {
        let text = "# a comment\n\n\nmodel  m \"what\"{\n\n input x:m in[0,1]   # short\n  input long_name in {1,2 ,  3} # longer\n\n\n\nlet y=x+1 ;let z = x -1\n      loop 3{\nadvance s=s+ -1\n}\n require y>=-1  and\nz<2\n\n}";
        let wanted = "# a comment\n\nmodel m \"what\" {\n  input x : m in [0, 1]         # short\n  input long_name in {1, 2, 3}  # longer\n\n  let y = x+1; let z = x - 1\n  loop 3 {\n    advance s = s + -1\n  }\n  require y >= -1 and\n      z < 2\n}\n";
        assert_eq!(formatted(text), wanted);
    }

    #[test]
    fn a_gap_that_means_something_stays() {
        for line in [
            "let a = 2 m/s",
            "let a = 2 m / t",
            "let a = 4 J/(mol*K) * t",
            "let a = 50 1/s",
            "let a = x^-2",
            "let a = -x^2",
            "let a = x*y - -y",
            "let a = \u{3b8}\u{b2} + 1",
            "let a = if x < 1 then -1 else -2",
            "require x > 0 implies -x < 0",
        ] {
            let text = format!("model m {{\n  {line}\n}}\n");
            assert_eq!(formatted(&text), text);
        }
    }

    #[test]
    fn a_line_that_goes_on_is_moved_to_the_right() {
        let text =
            "model m {\nlet a = (x\n+ y)\nrequire a > 0\nimplies a > -1\nlet b = f(\n1,\n2\n)\n}\n";
        let wanted = "model m {\n  let a = (x\n      + y)\n  require a > 0\n      implies a > -1\n  let b = f(\n      1,\n      2\n  )\n}\n";
        assert_eq!(formatted(text), wanted);
    }

    #[test]
    fn comments_stay_where_they_are() {
        let text = "/* one\n   two */\nmodel m { // here\n  let a = 1 /* aside */ + 2\n  # own line\n\n  # last\n}\n# after\n";
        assert_eq!(formatted(text), text.replace("m { // here", "m {  // here"));
    }

    #[test]
    fn what_cannot_be_read_is_not_touched() {
        assert!(format("test.ap", "model m { let a = \u{221a}2 }").is_err());
        assert!(format("test.ap", "model m { /* open }").is_err());
    }
}
