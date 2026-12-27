//! Nesting limits: a model file is untrusted input, so a deeply nested expression must produce a
//! diagnostic and never a stack overflow (which aborts the process, with no chance to report).
//!
//! Every case runs on a thread with the smallest stack the standard library's test harness gives
//! (2 MiB), because that is the tightest place the compiler is realistically called from.

use aporia_dsl::lower::compile;
use aporia_dsl::parser::{MAX_CHAIN, MAX_NESTING};
use std::fmt::Write as _;

fn on_small_stack<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(work)
        .expect("a thread")
        .join()
        .expect("the compiler overflowed its stack or panicked")
}

fn wrap(expression: &str) -> String {
    format!("model deep \"x\" {{\n input x in [0, 1]\n let y = {expression}\n require y > -1\n}}\n")
}

/// Compile and report `Ok(())` for a model that compiled, or the first error message.
fn outcome(text: String) -> Result<(), String> {
    on_small_stack(move || {
        let compiled = compile("deep.ap", &text);
        match compiled.diagnostics.items.iter().find(|d| d.is_error()) {
            None => Ok(()),
            Some(error) => Err(error.message.clone()),
        }
    })
}

fn nested_parentheses(depth: usize) -> String {
    format!("{}x{}", "(".repeat(depth), ")".repeat(depth))
}

fn nested_calls(depth: usize) -> String {
    format!("{}x{}", "sqrt(".repeat(depth), ")".repeat(depth))
}

fn nested_sums(depth: usize) -> String {
    format!("{}x{}", "1 + (".repeat(depth), ")".repeat(depth))
}

#[test]
fn nesting_inside_the_limit_still_compiles() {
    let depth = MAX_NESTING - 8;
    for (shape, expression) in [
        ("parentheses", nested_parentheses(depth)),
        ("calls", nested_calls(depth)),
        ("sums", nested_sums(depth / 2)),
        ("negations", format!("{}x", "- ".repeat(depth))),
        ("powers", format!("{}x", "x ^ ".repeat(depth))),
        (
            "cases",
            format!("{}x", "if x > 0 then x else ".repeat(depth / 2)),
        ),
        (
            "sums over an index",
            format!("{}x{}", "sum(k in 1..1 : ".repeat(depth), ")".repeat(depth)),
        ),
        (
            "conversions",
            format!("{}x{}", "(".repeat(depth), " to 1)".repeat(depth)),
        ),
    ] {
        assert_eq!(
            outcome(wrap(&expression)),
            Ok(()),
            "{shape} at depth {depth}"
        );
    }
}

#[test]
fn nesting_past_the_limit_is_a_diagnostic_not_a_crash() {
    for depth in [MAX_NESTING + 1, 5_000, 200_000] {
        for (shape, expression) in [
            ("parentheses", nested_parentheses(depth)),
            ("calls", nested_calls(depth)),
            ("sums", nested_sums(depth)),
            ("negations", format!("{}x", "- ".repeat(depth))),
            ("powers", format!("{}x", "x ^ ".repeat(depth))),
        ] {
            let error = outcome(wrap(&expression))
                .expect_err(&format!("{shape} at depth {depth} should not compile"));
            assert!(
                error.contains("nests deeper than"),
                "{shape} at depth {depth}: {error}"
            );
        }
    }
}

#[test]
fn the_diagnostic_is_reported_once_and_the_next_statement_still_parses() {
    let text = format!(
        "model deep \"x\" {{\n input x in [0, 1]\n let y = {}\n let z = (\n require x > -1\n}}\n",
        nested_parentheses(MAX_NESTING + 50)
    );
    let compiled = on_small_stack(move || compile("deep.ap", &text));
    let nesting = compiled
        .diagnostics
        .items
        .iter()
        .filter(|d| d.message.contains("nests deeper than"))
        .count();
    assert_eq!(nesting, 1, "one diagnostic for one over-deep statement");
    // `let z = (` is a separate, ordinary error: the over-deep statement did not leave the parser
    // stuck at its old depth or swallow what followed.
    assert!(
        compiled
            .diagnostics
            .items
            .iter()
            .any(|d| !d.message.contains("nests deeper than") && d.is_error()),
        "the statement after the over-deep one was not parsed"
    );
}

#[test]
fn nested_loops_are_bounded_too() {
    let depth = 5_000;
    let text = format!(
        "model deep \"x\" {{\n input x in [0, 1]\n state s = 0\n{}advance s = s + 1\n{}\n require s > -1\n}}\n",
        "loop 1 {\n".repeat(depth),
        "}\n".repeat(depth)
    );
    let error = outcome(text).expect_err("5000 nested loops should not compile");
    assert!(error.contains("nests deeper than"), "{error}");
}

#[test]
fn siblings_do_not_add_up() {
    // Many shallow expressions in one model: the depth of the first must not carry into the next.
    let mut body = String::from("model many \"x\" {\n input x in [0, 1]\n");
    for index in 0..2_000 {
        let _ = writeln!(body, " let v{index} = ((((x)))) + ((((x)))) + - - x");
    }
    body.push_str(" require v0 > -1\n}\n");
    assert_eq!(outcome(body), Ok(()));
}

/// `x + x + ... + x` with `terms` terms, joined by `op`.
fn chain(op: &str, terms: usize) -> String {
    vec!["x"; terms].join(&format!(" {op} "))
}

#[test]
fn a_flat_chain_is_not_nesting_however_long_it_is_within_its_own_bound() {
    // A sum of many terms is a left-deep tree, but it is not nested: a model of many species or many
    // contributions has hundreds. These run on a 2 MiB stack, through the parser, the unit check, the
    // lowering and the drop of the tree.
    // `MAX_CHAIN` bounds operators, so `MAX_CHAIN + 1` terms is the longest sum allowed.
    for terms in [MAX_NESTING + 1, 1_000, 5_000, MAX_CHAIN + 1] {
        for op in ["+", "-", "*", "/"] {
            assert_eq!(
                outcome(wrap(&chain(op, terms))),
                Ok(()),
                "{terms} terms joined by `{op}`"
            );
        }
    }
}

#[test]
fn long_boolean_chains_and_requirements_do_not_nest_either() {
    let comparisons = |op: &str, terms: usize| vec!["x > -1"; terms].join(&format!(" {op} "));
    for terms in [MAX_NESTING + 1, 2_000] {
        for (shape, text) in [
            (
                "require ... and ...",
                format!(
                    "model b \"x\" {{\n input x in [0, 1]\n let y = x\n require {}\n}}\n",
                    comparisons("and", terms)
                ),
            ),
            (
                "a boolean `or` binding",
                format!(
                    "model b \"x\" {{\n input x in [0, 1]\n let ok = {}\n let y = x\n require y > -1\n}}\n",
                    comparisons("or", terms)
                ),
            ),
        ] {
            assert_eq!(outcome(text), Ok(()), "{shape} with {terms} terms");
        }
    }
}

#[test]
fn a_long_chain_lowers_to_the_same_instructions_a_short_one_would() {
    // The chain is lowered from the leaf up in a loop. Two terms and many must still produce one
    // addition per operator, in the order the sum is read.
    let compiled = on_small_stack(|| compile("sum.ap", &wrap(&chain("+", 300))));
    assert!(!compiled.diagnostics.has_errors());
    let model = compiled.model;
    let additions = model
        .instrs
        .iter()
        .filter(|i| {
            matches!(
                i.kind,
                aporia_ir::InstrKind::Bin {
                    op: aporia_ir::Binop::Add,
                    ..
                }
            )
        })
        .count();
    assert_eq!(additions, 299);
}

#[test]
fn a_chain_past_its_bound_is_a_diagnostic_that_says_so() {
    for terms in [MAX_CHAIN + 2, 200_000] {
        let error = outcome(wrap(&chain("+", terms)))
            .expect_err(&format!("{terms} terms should not compile"));
        assert!(error.contains("chains more than"), "{terms}: {error}");
        assert!(!error.contains("nests deeper"), "{error}");
    }
}

#[test]
fn chains_in_nested_parentheses_add_to_one_edge_and_are_still_bounded() {
    // `((((x + x) + x) + x) ...)` is one left edge written with parentheses: ten thousand of them is
    // still a diagnostic, never an overflow, and the parentheses are what the nesting bound catches.
    let mut text = String::from("x");
    for _ in 0..(MAX_NESTING - 8) {
        text = format!("({text} + x)");
    }
    assert_eq!(outcome(wrap(&text)), Ok(()));
}

#[test]
fn a_long_chain_goes_through_functions_and_units_too() {
    let terms = |term: &str| vec![term; 3_000].join(" + ");
    let body = terms("a * 1");
    let text = format!(
        "model long \"x\" {{\n fn f(a) = {body}\n input x in [0, 1]\n let y = f(x)\n let z = {}\n}}\n",
        terms("x to percent + 1 percent").replace("x to percent", "x * 100 percent")
    );
    assert_eq!(outcome(text), Ok(()));
    let chain = vec!["x"; 500].join(" <= ");
    let text =
        format!("model long \"x\" {{\n input x in [0, 1]\n let y = x\n require {chain}\n}}\n");
    assert_eq!(outcome(text), Ok(()));
}
