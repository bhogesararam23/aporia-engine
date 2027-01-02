//! The reference of the model language (#273): its examples are run, and its lists are those of the program.

use aporia_dsl::builtins::{FUNCS, NAMED_CONSTANTS, PHYSICAL_CONSTANTS};
use aporia_dsl::span::Source;
use aporia_dsl::{lower::compile, token::Keyword, units};
use aporia_proof::{Limits, Reading, prove};
use std::collections::BTreeSet;
use std::path::Path;

fn page() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../documentation/language.md");
    std::fs::read_to_string(path).unwrap().replace('\r', "")
}

/// The examples with what the page says about each: nothing, `proven`, `broken`, or `refused` and why.
fn examples(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in page.split("\n```aporia").skip(1) {
        let (head, rest) = part.split_once('\n').unwrap();
        let body = rest.split("\n```").next().unwrap();
        let text = if body.trim_start().starts_with("model ") {
            body.to_string()
        } else {
            format!("model example \"\" {{\n{body}\n}}\n")
        };
        out.push((head.trim().to_string(), text));
    }
    out
}

#[test]
fn every_example_does_what_the_page_says() {
    let page = page();
    let examples = examples(&page);
    assert!(examples.len() >= 14, "{}", examples.len());
    for (claim, text) in examples {
        let compiled = compile("example.ap", &text);
        let shown = compiled
            .diagnostics
            .render_all(&Source::new("example.ap", &text));
        if let Some(why) = claim.strip_prefix("refused ") {
            assert!(shown.contains(why), "{text}\n{shown}");
            assert!(compiled.diagnostics.has_errors(), "{text}");
            continue;
        }
        assert!(compiled.diagnostics.is_empty(), "{text}\n{shown}");
        let model = &compiled.model;
        let mut broken = false;
        for rule in 0..model.constraints.len() {
            if claim.is_empty() {
                continue;
            }
            let proof = prove(model, rule, Reading::Exact, Limits::default()).unwrap();
            broken |= proof.broken > 0.0;
            assert!(
                claim != "proven" || proof.everywhere(),
                "{} is not proven in\n{text}",
                proof.rule
            );
        }
        assert_eq!(broken, claim == "broken", "{text}");
    }
}

/// Everything in backquotes in one section.
fn quoted(section: &str) -> BTreeSet<String> {
    let page = page();
    let start = page.find(&format!("\n## {section}\n")).expect(section);
    let rest = &page[start + 4..];
    let rest = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
    // Examples have a fence of three, and nothing in them counts.
    let outside: String = rest.split("```").step_by(2).collect();
    outside
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

#[test]
fn the_lists_are_complete() {
    let shown = quoted("Units");
    for unit in units::names() {
        assert!(
            shown.contains(unit),
            "the page does not have the unit `{unit}`"
        );
    }
    let shown = quoted("Functions");
    for function in FUNCS {
        let call = format!("{}(", function.name);
        assert!(
            shown.iter().any(|s| s.starts_with(&call)),
            "the page does not have `{}`",
            function.name
        );
    }
    let shaped = quoted("Vectors, matrices and complex numbers");
    for (name, _) in aporia_dsl::shapes::OPERATIONS {
        let call = format!("{name}(");
        assert!(
            shaped.iter().any(|s| s.starts_with(&call)),
            "the page does not have `{name}`"
        );
    }
    let constants = NAMED_CONSTANTS.iter().map(|c| c.0);
    for name in constants.chain(PHYSICAL_CONSTANTS.iter().map(|c| c.0)) {
        assert!(shown.contains(name), "the page does not have `{name}`");
    }
    // And the other way round: whatever is shown as a call is one.
    for call in shown.iter().filter_map(|s| s.split_once('(')) {
        let known = aporia_dsl::builtins::lookup(call.0).is_some();
        assert!(
            known || !call.0.chars().all(char::is_alphanumeric),
            "{call:?}"
        );
    }
}

#[test]
fn the_grammar_has_every_word_of_the_lexer() {
    let page = page();
    let start = page.find("\n## Grammar").unwrap();
    let words: BTreeSet<&str> = page[start..]
        .split(|c: char| !c.is_ascii_alphabetic())
        .collect();
    for word in words.clone() {
        if let Some(keyword) = Keyword::from_word(word) {
            assert_eq!(keyword.text(), word);
        }
    }
    for word in [
        "model",
        "input",
        "state",
        "output",
        "let",
        "advance",
        "loop",
        "watch",
        "require",
        "check",
        "in",
        "wrt",
        "and",
        "or",
        "not",
        "true",
        "false",
        "const",
        "fn",
        "solve",
        "flow",
        "steps",
        "has",
        "solutions",
        "within",
        "to",
        "if",
        "then",
        "else",
        "sum",
        "product",
    ] {
        assert!(words.contains(word), "the grammar does not have `{word}`");
    }
}
