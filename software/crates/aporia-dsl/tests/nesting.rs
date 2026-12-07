//! Nesting limits: a model file is untrusted input, so a deeply nested expression must produce a
//! diagnostic and never a stack overflow (which aborts the process, with no chance to report).
//!
//! Every case runs on a thread with the smallest stack the standard library's test harness gives
//! (2 MiB), because that is the tightest place the compiler is realistically called from.

use aporia_dsl::lower::compile;
use aporia_dsl::parser::MAX_NESTING;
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
        ("a long chain", vec!["x"; depth].join(" + ")),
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
            ("a long chain", vec!["x"; depth].join(" + ")),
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
