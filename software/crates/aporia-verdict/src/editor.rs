//! What an editor asks about a text: what is wrong with it, what a word means, where a name comes from, what could
//! stand here, and whether the rules are proven. The language server answers with it, and so does the page in a browser.

use crate::domains::catalogue;
use crate::explain::explain;
use crate::model::{Loaded, Read, compile_beside, read};
use aporia_dsl::ast::{AstModel, Member};
use aporia_dsl::span::{Diagnostics, Severity, Source, Span};
use aporia_dsl::token::{Punct, Token, TokenKind};
use aporia_dsl::words::{self, Role};
use aporia_dsl::{builtins, lexer, parser, units};
use aporia_proof::{Limits, Proof, Reading, applies, prove};
use std::fmt::Write as _;
use std::path::Path;

/// How bad it is, or how good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The text is no model.
    Error,
    Warning,
    /// A rule is false for some input.
    Broken,
    /// A rule is not decided.
    Open,
    Proven,
}

/// Something that is said about a part of the text, given in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub from: usize,
    pub to: usize,
    pub kind: Kind,
    pub text: String,
}

/// What the compiler has to say. Empty for a model that compiles.
#[must_use]
pub fn messages(path: &str, text: &str, beside: Option<&Path>) -> Vec<Note> {
    let read = match read(path, text.to_string(), beside) {
        Ok(read) => read,
        Err(message) => {
            // A file that is used and cannot be.
            let at = text.find("use").unwrap_or(0);
            return vec![Note {
                from: at,
                to: end_of_line(text, at),
                kind: Kind::Error,
                text: message,
            }];
        }
    };
    let items = read.compiled.diagnostics.items.iter();
    items
        .map(|item| {
            let place = item.labels.first().map_or(Span::new(0, 0), |l| l.span);
            let (from, to) = shown(text, place);
            let mut words = item.message.clone();
            for label in item.labels.iter().filter(|l| !l.message.is_empty()) {
                let _ = write!(words, " ({})", label.message);
            }
            if let Some(help) = &item.help {
                words.push('\n');
                words.push_str(help);
            }
            Note {
                from,
                to,
                kind: match item.severity {
                    Severity::Error => Kind::Error,
                    Severity::Warning | Severity::Note => Kind::Warning,
                },
                text: words,
            }
        })
        .collect()
}

/// A place that can be shown: at least one character, on one line, and in the text itself. What a model uses stands
/// behind it in one text, and what is wrong there is said at the first line.
fn shown(text: &str, place: Span) -> (usize, usize) {
    let (from, to) = (place.start as usize, place.end as usize);
    if from >= text.len() {
        let last = text.trim_end().len();
        let from = text[..last].rfind('\n').map_or(0, |n| n + 1);
        return if from >= last { (0, 0) } else { (from, last) };
    }
    let to = to.min(end_of_line(text, from));
    let next = text[from..].chars().next().map_or(0, char::len_utf8);
    (from, to.max(from + next))
}

fn end_of_line(text: &str, from: usize) -> usize {
    text[from..].find('\n').map_or(text.len(), |n| from + n)
}

/// What is proven of the rules of a text that compiles, with at most so many boxes for each. `keep_on` is asked between
/// two rules, because nobody waits for an answer to a text that was changed.
#[must_use]
pub fn verdicts(path: &Path, text: &str, boxes: usize, keep_on: &dyn Fn() -> bool) -> Vec<Note> {
    let Ok(loaded) = compile_beside(path, text.to_string()) else {
        return Vec::new();
    };
    let limits = Limits {
        boxes,
        ..Limits::default()
    };
    let mut out = Vec::new();
    for rule in 0..loaded.model.constraints.len() {
        let mut found = Vec::new();
        for reading in [Reading::Exact, Reading::Computed] {
            if !keep_on() {
                return Vec::new();
            }
            if applies(&loaded.model, rule, reading) {
                match prove(&loaded.model, rule, reading, limits) {
                    Ok(proof) => found.push(proof),
                    Err(_) => return Vec::new(),
                }
            }
        }
        out.push(verdict(&loaded, &found, text));
    }
    out
}

fn verdict(loaded: &Loaded, found: &[Proof], text: &str) -> Note {
    let open = found.iter().find(|p| !p.everywhere());
    let rule = found.first().map_or(0, |p| p.index);
    let place = loaded.rule_places.get(rule).copied();
    let (from, to) = shown(text, place.unwrap_or(Span::new(0, 0)));
    let (kind, words) = match open.and_then(|p| Some((p, explain(loaded, p)?))) {
        Some((proof, said)) => {
            let reading = match proof.reading {
                Reading::Computed if found[0].everywhere() => {
                    "proven in the real numbers; as binary64 calculates, "
                }
                _ => "",
            };
            let kind = if ["false", "undefined"].contains(&said.kind)
                && (proof.counterexample.is_some() || proof.largest_broken().is_some())
            {
                Kind::Broken
            } else {
                Kind::Open
            };
            (kind, format!("{reading}{}\n{}", said.because, said.next))
        }
        None => (
            Kind::Proven,
            if loaded.model.assumptions.is_empty() {
                "proven for every input".to_string()
            } else {
                "proven for every input that meets what is given".to_string()
            },
        ),
    };
    Note {
        from,
        to,
        kind,
        text: words,
    }
}

/// The tokens of a text that may not be a model yet.
fn tokens(text: &str) -> Vec<Token> {
    lexer::as_far_as_it_goes(text)
}

/// Which part of a text is what: `statement`, `word`, `function`, `constant`, `unit`, `number`, `text` or `comment`.
/// Names of the model are not among them.
#[must_use]
pub fn colours(text: &str) -> Vec<(usize, usize, &'static str)> {
    let mut out = Vec::new();
    let mut end = 0;
    let mut in_a_unit = false;
    let mut before: Option<TokenKind> = None;
    let mut last = 0;
    for token in tokens(text) {
        // The end of a text can be counted one further than it is.
        let place = |at: u32| (at as usize).min(text.len());
        let (from, to) = (place(token.span.start), place(token.span.end));
        if token.span.empty() && token.kind != TokenKind::Eof {
            continue;
        }
        let gap = text.get(end..from).unwrap_or("");
        out.extend(comments(gap).map(|(a, b)| (end + a, end + b, "comment")));
        // A unit stands behind a number, a colon or `to`, and has no space in it.
        let begins = matches!(
            &before,
            Some(TokenKind::Number { .. } | TokenKind::Punct(Punct::Colon))
        ) || matches!(&before, Some(TokenKind::Ident(w)) if w == "to");
        in_a_unit = begins || (in_a_unit && last == from);
        let role = |word: &str| {
            words::lookup(word).map(|w| match w.role {
                Role::Statement => "statement",
                Role::Part => "word",
                Role::Function => "function",
            })
        };
        let constant = |word: &str| {
            builtins::named_constant(word).is_some() || builtins::physical_constant(word).is_some()
        };
        let what = match &token.kind {
            TokenKind::Ident(word) if in_a_unit && units::is_known(word) => Some("unit"),
            TokenKind::Ident(word) => role(word).or(constant(word).then_some("constant")),
            TokenKind::Keyword(word) => role(word.text()),
            TokenKind::Number { .. } if in_a_unit && !begins => Some("unit"),
            TokenKind::Number { .. } => Some("number"),
            TokenKind::Str(_) => Some("text"),
            _ => None,
        };
        out.extend(what.map(|what| (from, to, what)));
        (end, last) = (to, to);
        before = Some(token.kind);
    }
    out
}

/// The comments in what stands between two words.
fn comments(gap: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut at = 0;
    std::iter::from_fn(move || {
        let rest = &gap[at..];
        let begin = ["#", "//", "/*"]
            .iter()
            .filter_map(|b| rest.find(b))
            .min()?;
        let from = at + begin;
        let words = &gap[from..];
        let length = if words.starts_with("/*") {
            words.rfind("*/").map_or(words.len(), |n| n + 2)
        } else {
            words.find('\n').unwrap_or(words.len())
        };
        at = from + length;
        Some((from, at))
    })
}

fn syntax(text: &str) -> Option<AstModel> {
    let source = Source::new("model.ap", text);
    let mut wrong = Diagnostics::new();
    let tokens = lexer::lex(&source, &mut wrong)?;
    parser::parse(&tokens, &mut wrong)
}

/// A name that the text gives to something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub name: String,
    /// `input`, `let`, `const` and so on.
    pub what: &'static str,
    /// The line it stands in, in bytes.
    pub line: (usize, usize),
    /// The name itself.
    pub place: (usize, usize),
    /// The sentence behind it.
    pub doc: String,
}

/// Every name of a text, in its order.
#[must_use]
pub fn names(text: &str) -> Vec<Named> {
    let Some(ast) = syntax(text) else {
        return Vec::new();
    };
    let tokens = tokens(text);
    let mut out = vec![named(
        text,
        &tokens,
        "model",
        &ast.name,
        ast.name_span,
        ast.doc.as_ref(),
    )];
    members(&ast.members, text, &tokens, &mut out);
    out
}

fn members(all: &[Member], text: &str, tokens: &[Token], out: &mut Vec<Named>) {
    for member in all {
        let (what, name, doc) = match member {
            Member::Input(d) => ("input", &d.name, d.doc.as_ref()),
            Member::State(d) => ("state", &d.name, None),
            Member::Output(d) => ("output", &d.name, None),
            Member::Const(d) => ("const", &d.name, None),
            Member::Let(d) => ("let", &d.name, None),
            Member::Fn(d) => ("fn", &d.name, None),
            Member::Solve(d) => {
                for u in &d.unknowns {
                    out.push(named(text, tokens, "solve", &u.name, member.span(), None));
                }
                continue;
            }
            Member::Use(d) => ("use", &d.name, None),
            Member::Loop(l) => {
                members(&l.body, text, tokens, out);
                continue;
            }
            _ => continue,
        };
        out.push(named(text, tokens, what, name, member.span(), doc));
    }
}

fn named(
    text: &str,
    tokens: &[Token],
    what: &'static str,
    name: &str,
    span: Span,
    doc: Option<&String>,
) -> Named {
    let from = span.start as usize;
    let start = text[..from].rfind('\n').map_or(0, |n| n + 1);
    let end = end_of_line(text, from);
    let is_it = |t: &&Token| {
        t.span.start as usize >= start && matches!(&t.kind, TokenKind::Ident(n) if n == name)
    };
    let place = tokens.iter().find(is_it).map_or(span, |t| t.span);
    let indent = text[start..end].len() - text[start..end].trim_start().len();
    Named {
        name: name.to_string(),
        what,
        line: (start + indent, end),
        place: (place.start as usize, place.end as usize),
        doc: doc.cloned().unwrap_or_default(),
    }
}

/// What a word means, in Markdown, and where it stands.
#[must_use]
pub fn hover(
    path: &str,
    text: &str,
    beside: Option<&Path>,
    at: usize,
) -> Option<(usize, usize, String)> {
    let tokens = tokens(text);
    let here =
        |t: &&Token| (t.span.start as usize..=t.span.end as usize).contains(&at) && !t.span.empty();
    // Also at its end, where the cursor stands after typing it.
    let (token, word) = tokens
        .iter()
        .rev()
        .filter(here)
        .find_map(|t| match &t.kind {
            TokenKind::Ident(name) => Some((t, name.as_str())),
            TokenKind::Keyword(word) => Some((t, word.text())),
            _ => None,
        })?;
    let (from, to) = (token.span.start as usize, token.span.end as usize);
    let said = of_the_model(path, text, beside, word).or_else(|| of_the_language(word))?;
    Some((from, to, said))
}

fn code(text: &str) -> String {
    format!("```aporia\n{}\n```", text.trim())
}

fn of_the_model(path: &str, text: &str, beside: Option<&Path>, word: &str) -> Option<String> {
    let names = names(text);
    let named = names.iter().find(|n| n.name == word)?;
    let mut out = code(&text[named.line.0..named.line.1]);
    if named.what == "use" {
        let law = law(&named.name)?;
        return Some(format!("{out}\n{}", law.1));
    }
    let known = read(path, text.to_string(), beside).ok();
    let unit = known.and_then(|Read { compiled, .. }| {
        let mut units = compiled.name_units.into_iter();
        units.find(|(n, _)| n == word).map(|(_, unit)| unit)
    });
    if let Some(unit) = unit {
        let unit = unit.describe();
        let _ = match unit.as_str() {
            "1" => write!(out, "\nA plain number."),
            _ => write!(out, "\nIn `{unit}`."),
        };
    }
    if !named.doc.is_empty() {
        let _ = write!(out, "\n\n{}", named.doc);
    }
    Some(out)
}

fn of_the_language(word: &str) -> Option<String> {
    if let Some(word) = words::lookup(word) {
        return Some(format!("{}\n{}", code(word.form), word.meaning));
    }
    if let Some((value, unit)) = builtins::physical_constant(word) {
        return Some(format!(
            "{}\nExact by definition.",
            code(&format!("{word} = {value:e}{}", unit.suffix()))
        ));
    }
    if let Some(value) = builtins::named_constant(word) {
        return Some(code(&format!("{word} = {value}")));
    }
    if let Some(unit) = units::lookup(word) {
        let same = unit.dim.to_canonical();
        let times = if unit.scale == 1.0 {
            String::new()
        } else {
            format!("{} ", unit.scale)
        };
        return Some(format!(
            "{}\nA unit.",
            code(&format!("1 {word} = {times}{same}"))
        ));
    }
    law(word).map(|(title, statement)| format!("**{title}**\n\n{statement}"))
}

/// The title of a law of the catalogue, and what it says.
fn law(name: &str) -> Option<(String, String)> {
    let id = name.replace('_', "-");
    let found = catalogue().1.into_iter().find(|l| l.id == id)?;
    Some((found.name, found.says))
}

/// The place where the name that stands at `at` gets its meaning.
#[must_use]
pub fn definition(text: &str, at: usize) -> Option<(usize, usize)> {
    let tokens = tokens(text);
    let here = |t: &&Token| (t.span.start as usize..=t.span.end as usize).contains(&at);
    let mut there = tokens.iter().rev().filter(here);
    let word = there.find_map(|t| match &t.kind {
        TokenKind::Ident(name) => Some(name.clone()),
        _ => None,
    })?;
    let names = names(text);
    names.iter().find(|n| n.name == word).map(|n| n.place)
}

/// Something that could stand at a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub word: String,
    /// `name`, `statement`, `word`, `function`, `constant`, `unit` or `law`.
    pub what: &'static str,
    pub form: String,
    pub meaning: String,
}

/// What could be written at a place. The editor leaves out what does not begin with the letters that are there.
#[must_use]
pub fn offers(text: &str, at: usize) -> Vec<Offer> {
    let start = text[..at].rfind('\n').map_or(0, |n| n + 1);
    let begun = |c: char| c.is_alphanumeric() || c == '_';
    let line = text[start..at].trim_end_matches(begun);
    let mut before = tokens(line);
    before.retain(|t| !t.span.empty());
    let last = before.last().map(|t| &t.kind);
    let offer = |word: &str, what, form: String, meaning: &str| Offer {
        word: word.to_string(),
        what,
        form,
        meaning: meaning.to_string(),
    };
    let is = |word: &str| matches!(last, Some(TokenKind::Ident(n)) if n == word);
    if is("use") {
        let laws = catalogue().1.into_iter();
        return laws
            .map(|l| offer(&l.id.replace('-', "_"), "law", l.name.clone(), &l.says))
            .collect();
    }
    let unit = || {
        let named = units::names().into_iter();
        named.map(|name| {
            let unit = units::lookup(name).map_or(String::new(), |u| u.dim.to_canonical());
            offer(name, "unit", unit, "")
        })
    };
    let in_brackets = before
        .iter()
        .any(|t| t.kind == TokenKind::Punct(Punct::LParen));
    if is("to") || (last == Some(&TokenKind::Punct(Punct::Colon)) && !in_brackets) {
        return unit().collect();
    }
    let of = |role: Role, what| {
        let all = words::WORDS.iter().filter(move |w| w.role == role);
        all.map(move |w| offer(w.word, what, w.form.to_string(), w.meaning))
    };
    if before.is_empty() {
        return of(Role::Statement, "statement").collect();
    }
    let mut out: Vec<Offer> = names_of_a_draft(text)
        .into_iter()
        .map(|(name, line)| offer(&name, "name", line, ""))
        .collect();
    out.extend(of(Role::Function, "function"));
    out.extend(of(Role::Part, "word"));
    let numbers = builtins::NAMED_CONSTANTS.iter().map(|c| c.0);
    let nature = builtins::PHYSICAL_CONSTANTS.iter().map(|c| c.0);
    out.extend(
        numbers
            .chain(nature)
            .map(|n| offer(n, "constant", String::new(), "")),
    );
    if matches!(last, Some(TokenKind::Number { .. })) {
        out.extend(unit());
    }
    out
}

/// The names of a text that is being written, and so is no model at the moment.
fn names_of_a_draft(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let mut parts = line.split(|c: char| !(c.is_alphanumeric() || c == '_'));
        let gives = ["input", "let", "const", "state", "output", "fn", "solve"];
        if parts.next().is_some_and(|w| gives.contains(&w))
            && let Some(name) = parts.next().filter(|n| !n.is_empty())
            && out.iter().all(|(n, _)| n != name)
        {
            out.push((name.to_string(), line.to_string()));
        }
    }
    out
}
