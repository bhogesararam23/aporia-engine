//! Colours for editors: a `TextMate` grammar, made from the tables that the compiler reads, so that the two cannot differ.

use aporia_dsl::words::{Role, WORDS};
use aporia_dsl::{builtins, units};
use aporia_store::Json;

/// The grammar as JSON. The file in `software/editors` is this text.
#[must_use]
pub fn textmate() -> String {
    let of = |role: Role| words(WORDS.iter().filter(|w| w.role == role).map(|w| w.word));
    let constants = words(
        builtins::NAMED_CONSTANTS
            .iter()
            .map(|c| c.0)
            .chain(builtins::PHYSICAL_CONSTANTS.iter().map(|c| c.0)),
    );
    let unit = format!(r"{}(?:\^-?\d+)?", words(units::names().into_iter()));
    let gives = "input|output|state|const|let|solve|advance";
    let comments = Json::object(vec![("include", Json::text("#comments"))]);
    let patterns = vec![
        comments.clone(),
        pair(
            r"\b(model)\s+([\p{L}_]\w*)",
            "keyword.control.aporia",
            "entity.name.type.aporia",
        ),
        pair(
            r"\b(fn)\s+([\p{L}_]\w*)",
            "keyword.control.aporia",
            "entity.name.function.aporia",
        ),
        pair(
            &format!(r"\b({gives})\s+([\p{{L}}_]\w*)"),
            "keyword.control.aporia",
            "variable.other.definition.aporia",
        ),
        // A unit stands behind a number, a colon or `to`, and has no space in it.
        Json::object(vec![
            (
                "match",
                Json::text(format!(
                    r"(?<=[\w\]}})]\s:\s|\d\s|\bto\s){unit}(?:[*/](?:{unit}|\({unit}(?:[*/]{unit})*\)))*(?!\w)"
                )),
            ),
            ("name", Json::text("support.type.unit.aporia")),
        ]),
        rule(
            "constant.numeric.aporia",
            r"\b\d[\d_]*(\.\d[\d_]*)?([eE][+-]?\d+)?\b",
        ),
        rule("keyword.control.aporia", &of(Role::Statement)),
        rule("keyword.operator.word.aporia", &of(Role::Part)),
        rule(
            "support.function.aporia",
            &format!(r"{}(?=\s*\()", of(Role::Function)),
        ),
        rule("constant.language.aporia", &constants),
        rule(
            "keyword.operator.aporia",
            r"<=|>=|==|!=|\*\*|\.\.|[-+*/^%<>=~\u2264\u2265\u2260\u2248\u00b7\u00d7\u22c5\u00f7\u2212]",
        ),
        block(
            "string.quoted.double.aporia",
            "\"",
            "\"|$",
            vec![rule("constant.character.escape.aporia", r"\\.")],
        ),
    ];
    let comments = Json::object(vec![(
        "patterns",
        Json::Arr(vec![
            rule("comment.line.aporia", "(#|//).*$"),
            block("comment.block.aporia", r"/\*", r"\*/", vec![comments]),
        ]),
    )]);
    Json::object(vec![
        ("name", Json::text("Aporia")),
        ("scopeName", Json::text("source.aporia")),
        ("fileTypes", Json::Arr(vec![Json::text("ap")])),
        (
            "comment",
            Json::text("Made from the tables of the compiler by aporia-verdict/src/grammar.rs. Do not edit."),
        ),
        ("patterns", Json::Arr(patterns)),
        ("repository", Json::object(vec![("comments", comments)])),
    ])
    .to_pretty()
}

fn rule(name: &str, pattern: &str) -> Json {
    Json::object(vec![
        ("name", Json::text(name)),
        ("match", Json::text(pattern)),
    ])
}

/// A pattern with two groups, each of which has its colour.
fn pair(pattern: &str, first: &str, second: &str) -> Json {
    let of = |name: &str| Json::object(vec![("name", Json::text(name))]);
    Json::object(vec![
        ("match", Json::text(pattern)),
        (
            "captures",
            Json::object(vec![("1", of(first)), ("2", of(second))]),
        ),
    ])
}

/// What stands between a beginning and an end.
fn block(name: &str, begin: &str, end: &str, inside: Vec<Json>) -> Json {
    Json::object(vec![
        ("name", Json::text(name)),
        ("begin", Json::text(begin)),
        ("end", Json::text(end)),
        ("patterns", Json::Arr(inside)),
    ])
}

/// One of these words, the longest first, because a pattern takes the first that fits.
fn words<'a>(all: impl Iterator<Item = &'a str>) -> String {
    let mut all: Vec<&str> = all.collect();
    all.sort_by_key(|w| (std::cmp::Reverse(w.len()), *w));
    all.dedup();
    format!(r"\b(?:{})\b", all.join("|"))
}
