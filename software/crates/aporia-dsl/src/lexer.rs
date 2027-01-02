//! The lexer.
//!
//! Tokens carry byte spans so every later phase can point back at the source. Lexing collects all
//! of its own errors instead of stopping at the first: a mistyped quote or a stray character usually
//! comes in threes, and reporting them together is what makes a benchmark file editable.

use crate::span::{Diagnostic, Diagnostics, Source, Span};
use crate::token::{Keyword, Punct, Token, TokenKind};

/// Lex a whole source file, appending findings to `out`.
///
/// Returns the token stream unless something was recorded at error severity. Warnings travel the
/// same channel and never suppress the tokens.
pub fn lex(src: &Source, out: &mut Diagnostics) -> Option<Vec<Token>> {
    let mut lexer = Lexer {
        text: src.text(),
        pos: 0,
        tokens: Vec::new(),
        errors: Vec::new(),
    };
    lexer.run();
    let tokens = lines_that_go_on(std::mem::take(&mut lexer.tokens));
    let failed = lexer.errors.iter().any(Diagnostic::is_error);
    out.items.append(&mut lexer.errors);
    if failed { None } else { Some(tokens) }
}

/// The words of a text as far as they can be read, for colours while somebody types.
#[must_use]
pub fn as_far_as_it_goes(text: &str) -> Vec<Token> {
    let mut lexer = Lexer {
        text,
        pos: 0,
        tokens: Vec::new(),
        errors: Vec::new(),
    };
    lexer.run();
    lexer.tokens
}

/// Leave out the ends of lines that end no statement: inside of `(` and `[`, after an operator, and before one,
/// because no statement begins with an operator.
fn lines_that_go_on(tokens: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::with_capacity(tokens.len());
    let mut open = 0usize;
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token.kind {
            TokenKind::Punct(Punct::LParen | Punct::LBracket) => open += 1,
            TokenKind::Punct(Punct::RParen | Punct::RBracket) => open = open.saturating_sub(1),
            TokenKind::Newline => {
                let next = tokens.peek().map(|t| &t.kind);
                // A bracket that is never closed is a mistake in one line, and not in the rest of the file.
                if next.is_some_and(begins_a_statement) {
                    open = 0;
                }
                let before = out.last().is_some_and(|t| goes_on(&t.kind, false));
                if open > 0 || before || next.is_some_and(|t| goes_on(t, true)) {
                    continue;
                }
            }
            _ => {}
        }
        out.push(token);
    }
    out
}

fn begins_a_statement(kind: &TokenKind) -> bool {
    use Keyword::{Advance, Check, Input, Let, Loop, Model, Output, Require, State, Watch};
    matches!(
        kind,
        TokenKind::Punct(Punct::RBrace)
            | TokenKind::Eof
            | TokenKind::Keyword(
                Model | Input | State | Output | Let | Advance | Loop | Watch | Require | Check
            )
    )
}

/// Whether a line goes on with this token at its beginning, or after it at its end.
pub(crate) fn goes_on(kind: &TokenKind, here: bool) -> bool {
    match kind {
        // After `not`, and after the `:` of `solve`, whose equations may begin on the next line.
        TokenKind::Punct(Punct::Colon) | TokenKind::Keyword(Keyword::Not) => !here,
        TokenKind::Punct(p) => matches!(
            p,
            Punct::Plus
                | Punct::Minus
                | Punct::Star
                | Punct::Slash
                | Punct::Caret
                | Punct::Percent
                | Punct::Lt
                | Punct::Le
                | Punct::Gt
                | Punct::Ge
                | Punct::Eq
                | Punct::Ne
                | Punct::Approx
                | Punct::Comma
                | Punct::Equals
                | Punct::DotDot
        ),
        TokenKind::Keyword(Keyword::And | Keyword::Or) => true,
        TokenKind::Ident(word) => matches!(word.as_str(), "implies" | "then" | "else"),
        _ => false,
    }
}

/// The word for a Greek letter, with a capital for a capital one.
fn greek_letter(ch: char) -> Option<String> {
    const WORDS: [&str; 25] = [
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa",
        "lambda", "mu", "nu", "xi", "omicron", "pi", "rho", "sigma", "sigma", "tau", "upsilon",
        "phi", "chi", "psi", "omega",
    ];
    let code = u32::from(ch);
    let word = |first: u32| WORDS.get((code - first) as usize).map(|w| (*w).to_string());
    match code {
        0x3b1..=0x3c9 => word(0x3b1),
        0x391..=0x3a9 if code != 0x3a2 => word(0x391).map(|w| w[..1].to_uppercase() + &w[1..]),
        // The micro sign, and the other shapes of theta, phi and epsilon.
        0xb5 => Some("mu".to_string()),
        0x3d1 => Some("theta".to_string()),
        0x3d5 => Some("phi".to_string()),
        0x3f5 => Some("epsilon".to_string()),
        _ => None,
    }
}

struct Lexer<'a> {
    text: &'a str,
    pos: usize,
    tokens: Vec<Token>,
    errors: Vec<Diagnostic>,
}

impl Lexer<'_> {
    fn error(&mut self, span: Span, message: impl Into<String>) {
        self.errors.push(Diagnostic::error(message, span));
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.text.as_bytes().get(self.pos + ahead).copied()
    }

    /// The character starting at `offset`, assuming `offset` is a char boundary. Every place that
    /// advances `pos` moves by whole characters, so it always is.
    fn char_at(&self, offset: usize) -> Option<char> {
        self.text[offset..].chars().next()
    }

    fn run(&mut self) {
        let mut at_line_start = true;
        while self.pos < self.text.len() {
            let end = self.pos as u32;
            if self.skip_trivia() {
                if !at_line_start {
                    // The end of this line, and not the beginning of the next one.
                    self.tokens.push(Token {
                        kind: TokenKind::Newline,
                        span: Span::new(end, end),
                    });
                }
                at_line_start = true;
                continue;
            }
            at_line_start = false;
            if !self.one_token() {
                // The problem is recorded. Skip one character so a single stray byte does not
                // cascade into one error per remaining token.
                if let Some(ch) = self.char_at(self.pos) {
                    self.pos += ch.len_utf8();
                } else {
                    self.pos += 1;
                }
            }
        }
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::new(self.pos as u32, self.pos as u32),
        });
    }

    /// Consume whitespace and comments; true when a line boundary was crossed.
    fn skip_trivia(&mut self) -> bool {
        let mut crossed = false;
        loop {
            match self.peek(0) {
                Some(b'\n') => {
                    self.pos += 1;
                    crossed = true;
                }
                Some(b' ' | b'\t' | b'\r') => self.pos += 1,
                Some(b'#') => self.skip_line(),
                Some(b'/') if self.peek(1) == Some(b'/') => self.skip_line(),
                Some(b'/') if self.peek(1) == Some(b'*') => self.skip_block_comment(),
                _ => break,
            }
        }
        crossed
    }

    fn skip_line(&mut self) {
        while self.peek(0).is_some_and(|c| c != b'\n') {
            self.pos += 1;
        }
    }

    fn skip_block_comment(&mut self) {
        let start = self.pos;
        self.pos += 2;
        let mut depth = 1usize;
        while self.pos < self.text.len() && depth > 0 {
            match (self.peek(0), self.peek(1)) {
                (Some(b'/'), Some(b'*')) => {
                    depth += 1;
                    self.pos += 2;
                }
                (Some(b'*'), Some(b'/')) => {
                    depth -= 1;
                    self.pos += 2;
                }
                (Some(_), _) => self.pos += 1,
                (None, _) => break,
            }
        }
        if depth > 0 {
            self.error(
                Span::new(start as u32, self.pos as u32),
                "block comment is never closed",
            );
        }
    }

    fn one_token(&mut self) -> bool {
        let start = self.pos;
        let Some(c) = self.peek(0) else {
            return false;
        };
        match c {
            b'"' => self.string(start),
            b'0'..=b'9' => self.number(start),
            b'.' if self.peek(1).is_some_and(|d| d.is_ascii_digit()) => self.number(start),
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.word(start),
            other if !other.is_ascii() => {
                if self.sign(start) {
                    return true;
                }
                if self.char_at(start).and_then(greek_letter).is_some() {
                    return self.word(start);
                }
                self.foreign_letter();
                true
            }
            other => self.punct(start, other),
        }
    }

    /// Signs of mathematics that have a spelling on every keyboard.
    fn sign(&mut self, start: usize) -> bool {
        let Some(ch) = self.char_at(start) else {
            return false;
        };
        let end = start + ch.len_utf8();
        let span = Span::new(start as u32, end as u32);
        let power = |value: f64| {
            vec![
                TokenKind::Punct(Punct::Caret),
                TokenKind::Number { value, int: true },
            ]
        };
        let kinds = match ch {
            '\u{2264}' => vec![TokenKind::Punct(Punct::Le)],
            '\u{2265}' => vec![TokenKind::Punct(Punct::Ge)],
            '\u{2260}' => vec![TokenKind::Punct(Punct::Ne)],
            '\u{2248}' => vec![TokenKind::Punct(Punct::Approx)],
            '\u{b7}' | '\u{d7}' | '\u{22c5}' => vec![TokenKind::Punct(Punct::Star)],
            '\u{f7}' => vec![TokenKind::Punct(Punct::Slash)],
            '\u{2212}' => vec![TokenKind::Punct(Punct::Minus)],
            '\u{221e}' => vec![TokenKind::Ident("inf".to_string())],
            '\u{b2}' => power(2.0),
            '\u{b3}' => power(3.0),
            _ => return false,
        };
        self.pos = end;
        let tokens = kinds.into_iter().map(|kind| Token { kind, span });
        self.tokens.extend(tokens);
        true
    }

    /// A letter that is neither ASCII nor Greek. Many of them look like one that is, and two names that look
    /// the same and are not are the last thing a model needs.
    fn foreign_letter(&mut self) {
        let at = self.pos;
        let ch = self.char_at(at).unwrap_or('\u{fffd}');
        let help = match ch {
            '\u{221a}' => "the square root is `sqrt(x)`",
            '\u{b0}' => "an angle in degrees has the unit `deg`; temperatures are in `K`",
            '\u{2211}' => "a sum is written `sum(k in 1..10 : 1 / k^2)`",
            _ => "a name is made of the letters a to z, Greek letters, digits and `_`",
        };
        self.errors.push(
            Diagnostic::error(
                format!("`{ch}` cannot stand in a model"),
                Span::new(at as u32, (at + ch.len_utf8()) as u32),
            )
            .with_help(help),
        );
        self.pos = at + ch.len_utf8();
    }

    /// A name. A Greek letter is the word for it: `θ` is `theta`, and `Δt` is `Delta_t`, so that a report can
    /// be typed and searched on any keyboard, and there is one name and not two that look alike.
    fn word(&mut self, start: usize) -> bool {
        let mut text = String::new();
        let mut greek = false;
        while let Some(ch) = self.char_at(self.pos) {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                if greek && ch != '_' {
                    text.push('_');
                }
                greek = false;
                text.push(ch);
            } else if let Some(name) = greek_letter(ch) {
                if !text.is_empty() && !text.ends_with('_') {
                    text.push('_');
                }
                text.push_str(&name);
                greek = true;
            } else if ch.is_alphabetic() {
                self.foreign_letter();
                return true;
            } else if ch == '.' && !greek && self.a_name_follows() {
                // `beam.area`: what the model `beam` calls `area`.
                text.push('.');
            } else {
                break;
            }
            self.pos += ch.len_utf8();
        }
        let span = Span::new(start as u32, self.pos as u32);
        if text.contains("__") || text.trim_start_matches('_').ends_with('_') {
            self.errors.push(
                Diagnostic::warning(
                    format!("identifier `{text}` uses an unusual underscore pattern"),
                    span,
                )
                .with_help("APORIA identifiers are words, optionally joined by one underscore"),
            );
        }
        let kind = match Keyword::from_word(&text) {
            Some(kw) => TokenKind::Keyword(kw),
            None => TokenKind::Ident(text),
        };
        self.tokens.push(Token { kind, span });
        true
    }

    /// Whether a letter stands behind the current character.
    fn a_name_follows(&self) -> bool {
        self.char_at(self.pos + 1)
            .is_some_and(|c| c.is_ascii_alphabetic() || greek_letter(c).is_some())
    }

    fn number(&mut self, start: usize) -> bool {
        let mut int = true;
        self.take_digits();
        if self.peek(0) == Some(b'.')
            && self
                .peek(1)
                .is_some_and(|c| c.is_ascii_digit() || c == b'_')
        {
            int = false;
            self.pos += 1;
            self.take_digits();
        }
        if self.at_exponent() {
            int = false;
            self.pos += 1;
            if matches!(self.peek(0), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            self.take_digits();
        }
        let raw: String = self.text[start..self.pos]
            .chars()
            .filter(|c| *c != '_')
            .collect();
        let span = Span::new(start as u32, self.pos as u32);
        if int
            && !raw
                .parse::<i64>()
                .is_ok_and(|v| v as f64 as i128 == i128::from(v))
        {
            // It would be rounded, or stop at the largest 64-bit integer, and nobody would know (#260).
            self.errors.push(
                Diagnostic::error(
                    format!("`{raw}` is a whole number with more digits than binary64 holds"),
                    span,
                )
                .with_help(
                    "write `1e20` for a real number of that size, or a sum such as `10^39 + 3` for a \
                     whole one",
                ),
            );
            return true;
        }
        if let Ok(value) = raw.parse::<f64>() {
            self.tokens.push(Token {
                kind: TokenKind::Number { value, int },
                span,
            });
        } else {
            self.error(
                span,
                format!("`{raw}` is not a number APORIA can hold in an f64"),
            );
        }
        true
    }

    /// Is `pos` sitting on an exponent part, i.e. `e`/`E` followed by digits or a sign and digits?
    fn at_exponent(&self) -> bool {
        let Some(head) = self.peek(0) else {
            return false;
        };
        if head != b'e' && head != b'E' {
            return false;
        }
        let Some(next) = self.peek(1) else {
            return false;
        };
        // `e3`, `e+3` and `e-3` are exponents. A trailing `e` on its own is the constant.
        if next.is_ascii_digit() {
            return true;
        }
        (next == b'+' || next == b'-') && self.peek(2).is_some_and(|d| d.is_ascii_digit())
    }

    fn take_digits(&mut self) {
        while self
            .peek(0)
            .is_some_and(|c| c.is_ascii_digit() || c == b'_')
        {
            self.pos += 1;
        }
    }

    fn string(&mut self, start: usize) -> bool {
        self.pos += 1;
        let mut value = String::new();
        loop {
            match self.peek(0) {
                None => {
                    self.error(
                        Span::new(start as u32, self.pos as u32),
                        "string literal is never closed",
                    );
                    return true;
                }
                Some(b'\n') => {
                    self.error(
                        Span::new(start as u32, self.pos as u32),
                        "string literal ends at the line break",
                    );
                    return true;
                }
                Some(b'"') => {
                    self.pos += 1;
                    self.tokens.push(Token {
                        kind: TokenKind::Str(value),
                        span: Span::new(start as u32, self.pos as u32),
                    });
                    return true;
                }
                Some(b'\\') => {
                    self.pos += 1;
                    let at = self.pos;
                    match self.peek(0) {
                        Some(b'n') => value.push('\n'),
                        Some(b't') => value.push('\t'),
                        Some(b'"') => value.push('"'),
                        Some(b'\\') => value.push('\\'),
                        _ => {
                            // The escaped character may be multi-byte; stepping one byte would leave
                            // `pos` inside it and the next slice would panic (#124).
                            let width = self.char_at(at).map_or(1, char::len_utf8);
                            self.error(
                                Span::new(at as u32, (at + width) as u32),
                                "unknown escape in a string: only backslash-n, backslash-t, backslash-quote and backslash-backslash are recognised",
                            );
                            self.pos += width;
                            continue;
                        }
                    }
                    self.pos += 1;
                }
                Some(_) => {
                    let ch = self.char_at(self.pos).unwrap();
                    value.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
    }

    fn punct(&mut self, start: usize, c: u8) -> bool {
        let next = self.peek(1);
        let (punct, width) = match (c, next) {
            (b'{', _) => (Punct::LBrace, 1),
            (b'}', _) => (Punct::RBrace, 1),
            (b'(', _) => (Punct::LParen, 1),
            (b')', _) => (Punct::RParen, 1),
            (b'[', _) => (Punct::LBracket, 1),
            (b']', _) => (Punct::RBracket, 1),
            (b',', _) => (Punct::Comma, 1),
            (b':', _) => (Punct::Colon, 1),
            (b';', _) => (Punct::Semi, 1),
            (b'+', _) => (Punct::Plus, 1),
            (b'-', Some(b'-')) => {
                self.error(
                    Span::new(start as u32, (start + 2) as u32),
                    "`--` is not an operator; a comment starts with `#` or `//`",
                );
                return false;
            }
            (b'-', _) => (Punct::Minus, 1),
            (b'*', Some(b'*')) => (Punct::Caret, 2),
            (b'*', _) => (Punct::Star, 1),
            (b'/', _) => (Punct::Slash, 1),
            (b'^', _) => (Punct::Caret, 1),
            (b'%', _) => (Punct::Percent, 1),
            (b'~', _) => (Punct::Approx, 1),
            (b'\'', _) => (Punct::Prime, 1),
            (b'.', Some(b'.')) => (Punct::DotDot, 2),
            (b'=', Some(b'=')) => (Punct::Eq, 2),
            (b'=', _) => (Punct::Equals, 1),
            (b'!', Some(b'=')) => (Punct::Ne, 2),
            (b'<', Some(b'=')) => (Punct::Le, 2),
            (b'<', _) => (Punct::Lt, 1),
            (b'>', Some(b'=')) => (Punct::Ge, 2),
            (b'>', _) => (Punct::Gt, 1),
            (b'!', _) => {
                self.error(
                    Span::new(start as u32, (start + 1) as u32),
                    "`!` only appears as part of `!=`; negation is `not`, and n! is `product(k in 1..n : k)`",
                );
                return false;
            }
            _ => {
                let ch = self.char_at(start).unwrap_or('\u{fffd}');
                let said = "unexpected character `|`";
                if ch == '|' && self.errors.iter().any(|e| e.message == said) {
                    // `|x|` is one mistake and not two.
                    return false;
                }
                let span = Span::new(start as u32, (start + ch.len_utf8()) as u32);
                let mut found = Diagnostic::error(format!("unexpected character `{ch}`"), span);
                found.help = match ch {
                    '?' => Some("a formula with cases is written `if a < b then x else y`"),
                    '|' => Some("the absolute value is `abs(x)`"),
                    '&' => Some("two conditions are joined with `and`"),
                    '.' => Some("a decimal number has a digit behind the point"),
                    _ => None,
                }
                .map(str::to_string);
                self.errors.push(found);
                return false;
            }
        };
        self.pos += width;
        self.tokens.push(Token {
            kind: TokenKind::Punct(punct),
            span: Span::new(start as u32, self.pos as u32),
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<TokenKind> {
        let src = Source::new("t.ap", text);
        let mut d = Diagnostics::new();
        lex(&src, &mut d)
            .unwrap_or_else(|| panic!("expected {text:?} to lex, got: {d}"))
            .into_iter()
            .map(|t| t.kind)
            .collect()
    }

    /// Lex expecting failure, and return the first error-severity message.
    fn first_error(text: &str) -> String {
        let src = Source::new("t.ap", text);
        let mut d = Diagnostics::new();
        assert!(lex(&src, &mut d).is_none(), "expected {text:?} to fail");
        d.items
            .iter()
            .find(|x| x.is_error())
            .unwrap_or_else(|| panic!("expected an error severity from {text:?}: {d}"))
            .message
            .clone()
    }

    #[test]
    fn keywords_and_identifiers_are_told_apart() {
        let ks = kinds("input velocity\n");
        assert_eq!(ks[0], TokenKind::Keyword(Keyword::Input));
        assert_eq!(ks[1], TokenKind::Ident("velocity".into()));
        assert_eq!(ks[2], TokenKind::Newline);
        assert_eq!(ks[3], TokenKind::Eof);
    }

    #[test]
    fn numbers_carry_their_written_form() {
        let ks = kinds("1 1.0 1e3 1_000 .5\n");
        let ints: Vec<bool> = ks
            .iter()
            .filter_map(|k| match k {
                TokenKind::Number { int, .. } => Some(*int),
                _ => None,
            })
            .collect();
        assert_eq!(ints, vec![true, false, false, true, false]);
    }

    #[test]
    fn digit_separators_are_stripped_but_do_not_change_the_value() {
        assert_eq!(
            kinds("1_000_000\n")[0],
            TokenKind::Number {
                value: 1e6,
                int: true
            }
        );
    }

    #[test]
    fn two_character_operators_win_over_one() {
        let ks = kinds("a <= b >= c == d != e ~ f\n");
        for p in [Punct::Le, Punct::Ge, Punct::Eq, Punct::Ne, Punct::Approx] {
            assert!(ks.contains(&TokenKind::Punct(p)), "missing {p:?}");
        }
    }

    #[test]
    fn every_operator_the_grammar_needs_is_a_token() {
        let ks = kinds("- + * / ^ % ( ) [ ] { } , : = < > <= >= == != ~\n");
        let puncts: Vec<Punct> = ks
            .iter()
            .filter_map(|k| match k {
                TokenKind::Punct(p) => Some(*p),
                _ => None,
            })
            .collect();
        assert_eq!(puncts.len(), 22, "{puncts:?}");
        assert!(puncts.contains(&Punct::Minus));
    }

    #[test]
    fn units_lex_as_ordinary_operator_sequences() {
        // `m/s^2` needs no special unit token: the parser reads it as an expression and the checker
        // evaluates it in the unit algebra.
        let ks = kinds("m/s^2\n");
        let puncts: Vec<Punct> = ks
            .iter()
            .filter_map(|k| match k {
                TokenKind::Punct(p) => Some(*p),
                _ => None,
            })
            .collect();
        assert_eq!(puncts, vec![Punct::Slash, Punct::Caret]);
    }

    #[test]
    fn both_comment_styles_stop_at_the_line_end() {
        assert_eq!(kinds("let x = 1 # note\n"), kinds("let x = 1 // note\n"));
        assert_eq!(kinds("a /* gone */ b\n").len(), 4);
    }

    #[test]
    fn block_comments_nest() {
        let ks = kinds("a /* x /* y */ z */ b\n");
        assert_eq!(ks.len(), 4, "ident, ident, newline, eof");
    }

    #[test]
    fn several_blank_lines_are_one_statement_break() {
        let newlines = kinds("a\n\n\nb\n")
            .iter()
            .filter(|k| **k == TokenKind::Newline)
            .count();
        assert_eq!(newlines, 2);
    }

    #[test]
    fn a_leading_blank_line_does_not_make_an_empty_statement() {
        let newlines = kinds("\n\na\n")
            .iter()
            .filter(|k| **k == TokenKind::Newline)
            .count();
        assert_eq!(newlines, 1);
    }

    #[test]
    fn unterminated_string_is_reported_not_panicked() {
        assert!(first_error("model \"oops\n").contains("string literal"));
    }

    #[test]
    fn unclosed_block_comment_is_reported() {
        assert!(first_error("a /* never ends").contains("block comment"));
    }

    #[test]
    fn a_greek_letter_is_the_word_for_it() {
        for (text, word) in [
            ("α", "alpha"),
            ("Ω", "Omega"),
            ("ς", "sigma"),
            ("µ", "mu"),
            ("Δt", "Delta_t"),
            ("θ_0", "theta_0"),
            ("θ0", "theta_0"),
            ("x_μν", "x_mu_nu"),
            ("ϕ", "phi"),
        ] {
            assert_eq!(kinds(text)[0], TokenKind::Ident(word.to_string()), "{text}");
        }
    }

    #[test]
    fn double_dash_suggests_a_comment() {
        assert!(first_error("a -- b").contains("comment"));
    }

    #[test]
    fn a_bare_bang_explains_itself() {
        assert!(first_error("a ! b").contains("negation is `not`"));
    }

    #[test]
    fn spans_point_at_the_exact_token() {
        let src = Source::new("t.ap", "input gravity : m/s^2\n");
        let mut d = Diagnostics::new();
        let toks = lex(&src, &mut d).unwrap();
        let gravity = toks
            .iter()
            .find(|t| t.kind == TokenKind::Ident("gravity".into()))
            .unwrap();
        assert_eq!(
            &src.text()[gravity.span.start as usize..gravity.span.end as usize],
            "gravity"
        );
    }

    #[test]
    fn escapes_in_strings_are_understood() {
        let strs: Vec<String> = kinds("\"a\\nb\" \"c\\\"d\" \"e\\\\f\"\n")
            .iter()
            .filter_map(|k| match k {
                TokenKind::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            strs,
            vec!["a\nb".to_string(), "c\"d".to_string(), "e\\f".to_string()]
        );
    }

    #[test]
    fn several_errors_on_a_line_are_all_reported() {
        let src = Source::new("t.ap", "let a = 1 ? ? ?\n");
        let mut d = Diagnostics::new();
        assert!(lex(&src, &mut d).is_none());
        assert_eq!(d.error_count(), 3, "{:?}", d.items);
    }

    #[test]
    fn an_unknown_escape_before_a_multibyte_character_is_an_error_not_a_panic() {
        // #124: the lexer stepped one byte past the backslash and left `pos` inside the character.
        for text in [
            "\"\\\u{e9}\"\n",
            "\"\\\u{1d518}x\"\n",
            "\"\\\u{feff}",
            "\"\\\u{65e5}\u{672c}\"\n",
        ] {
            let src = Source::new("t.ap", text);
            let mut d = Diagnostics::new();
            assert!(lex(&src, &mut d).is_none(), "{text:?}");
            assert!(d.error_count() >= 1, "{text:?}: {:?}", d.items);
            assert!(
                d.items.iter().any(|i| i.message.contains("unknown escape")),
                "{text:?}: {:?}",
                d.items
            );
        }
    }

    #[test]
    fn a_whole_number_is_the_one_that_was_written_or_an_error() {
        for text in ["9007199254740992", "1_000_000_000_000_000", "0"] {
            assert!(matches!(
                &kinds(text)[0],
                TokenKind::Number { int: true, .. }
            ));
        }
        for text in [
            "9007199254740993",
            "100000000000000000000",
            "9223372036854775807",
        ] {
            let src = Source::new("t.ap", text);
            let mut d = Diagnostics::new();
            let _ = lex(&src, &mut d);
            assert_eq!(d.error_count(), 1, "{text}: {:?}", d.items);
            assert!(d.items[0].message.contains(text));
        }
        // With a point or an exponent it is a real number, and those are rounded as always.
        assert!(matches!(
            &kinds("6.02214076e23")[0],
            TokenKind::Number { int: false, .. }
        ));
    }

    #[test]
    fn a_non_ascii_string_body_is_kept_not_rejected() {
        // Model documentation may legitimately contain any character.
        let ks = kinds("\"energy \u{03b1} drift\"\n");
        assert!(matches!(&ks[0], TokenKind::Str(s) if s == "energy \u{03b1} drift"));
    }
}

#[test]
fn a_warning_does_not_lose_the_tokens() {
    let src = Source::new("t.ap", "let a__b = 1\n");
    let mut d = Diagnostics::new();
    let toks = lex(&src, &mut d).expect("a warning is not an error");
    assert_eq!(d.warning_count(), 1, "{:?}", d.items);
    assert!(toks.iter().any(|t| t.kind.describe().contains("a__b")));
}
