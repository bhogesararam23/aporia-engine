//! Constants, functions, sums and the number of a step are ways to write a model down shorter. So a model
//! that uses them has to be the *same* model as the long one: the same instructions, to the last bit.

use aporia_dsl::lower::compile;
use aporia_dsl::span::Source;

fn instructions(body: &str) -> String {
    let text = format!("model m \"\" {{\n{body}\n}}\n");
    let compiled = compile("t.ap", &text);
    let shown = compiled.diagnostics.render_all(&Source::new("t.ap", &text));
    assert!(compiled.diagnostics.is_empty(), "{shown}\n{text}");
    aporia_ir::to_text(&compiled.model)
}

fn same(short: &str, long: &str) {
    let (a, b) = (instructions(short), instructions(long));
    assert!(a == b, "{short}\nis\n{a}\nand not\n{b}");
}

/// The errors, each with its help behind it.
fn refused(body: &str) -> Vec<String> {
    let text = format!("model m \"\" {{\n{body}\n}}\n");
    let compiled = compile("t.ap", &text);
    assert!(compiled.diagnostics.has_errors(), "accepted:\n{text}");
    let _ = compiled.diagnostics.render_all(&Source::new("t.ap", &text));
    let items = compiled.diagnostics.items.iter().filter(|d| d.is_error());
    items
        .map(|d| match &d.help {
            Some(help) => format!("{} | {help}", d.message),
            None => d.message.clone(),
        })
        .collect()
}

#[test]
fn a_constant_is_the_number_it_stands_for() {
    same(
        "const g = 9.81 m/s^2\nconst top = 2 * 3\ninput m : kg in [1, top]\nlet y : N = m * g",
        "input m : kg in [1, 6]\nlet y : N = m * 9.81 m/s^2",
    );
    same(
        "const limit : km = 5\ninput x : m in [0, limit]\nlet y = x\nrequire y <= limit",
        "input x : m in [0, 5000]\nlet y = x\nrequire y <= 5 km",
    );
    same(
        "const n = 4\nstate a = 1.0\nloop n {\nadvance a = a / 2\n}",
        "state a = 1.0\nloop 4 {\nadvance a = a / 2\n}",
    );
}

#[test]
fn a_function_is_its_body_in_the_place_of_its_call() {
    same(
        "fn kinetic(m : kg, v : m/s) : J = m * v^2 / 2\ninput a : kg in [1, 2]\ninput b : m/s in [1, 2]\n\
         let y = kinetic(a, b) - kinetic(1 kg, b)",
        "input a : kg in [1, 2]\ninput b : m/s in [1, 2]\nlet y = a * b^2 / 2 - 1 kg * b^2 / 2",
    );
    // A function that uses another one, and an argument with the name of a constant.
    same(
        "const g = 3.0\nfn twice(g) = 2 * g\nfn more(x) = twice(x + 1) + g\ninput a in [1, 2]\nlet y = more(a^2)",
        "input a in [1, 2]\nlet y = 2 * (a^2 + 1) + 3.0",
    );
    // An argument is a number of its unit when it is written as a plain number.
    same(
        "fn speed(d : km, t : h) = d / t to m/s\ninput t : h in [1, 2]\nlet y = speed(36, t)",
        "input t : h in [1, 2]\nlet y = 36 km / t to m/s",
    );
}

#[test]
fn a_sum_is_its_terms() {
    same(
        "input x in [1, 2]\nlet y = sum(k in 1..4 : x^k / k)",
        "input x in [1, 2]\nlet y = x^1 / 1 + x^2 / 2 + x^3 / 3 + x^4 / 4",
    );
    same(
        "input x in [1, 2]\nlet y = x * product(k in 1..5 : k)",
        "input x in [1, 2]\nlet y = x * (1 * 2 * 3 * 4 * 5)",
    );
    // One inside another, a range from below zero, and a range with nothing in it.
    same(
        "const n = 2\ninput x in [1, 2]\nlet y = x * sum(i in 1..n : sum(j in -1..i : i * j + 0.5))",
        "input x in [1, 2]\nlet y = x * ((1 * -1 + 0.5) + (1 * 0 + 0.5) + (1 * 1 + 0.5) + \
         ((2 * -1 + 0.5) + (2 * 0 + 0.5) + (2 * 1 + 0.5) + (2 * 2 + 0.5)))",
    );
    same(
        "input x in [1, 2]\nlet y = x + sum(k in 1..0 : x) + product(k in 1..0 : x)",
        "input x in [1, 2]\nlet y = x + 0 + 1",
    );
    // The name inside the sum is its own, also when an argument uses the same one.
    same(
        "fn ladder(x) = sum(k in 1..2 : k * x)\ninput k in [1, 2]\nlet y = ladder(k)",
        "input k in [1, 2]\nlet y = 1 * k + 2 * k",
    );
    same(
        "fn power_sum(x, n) = sum(k in 1..n : x^k)\ninput x in [1, 2]\nlet y = power_sum(x, 3)",
        "input x in [1, 2]\nlet y = x^1 + x^2 + x^3",
    );
}

#[test]
fn a_comparison_between_two_ends_is_two_comparisons() {
    same(
        "input x in [1, 2]\nlet y = x\nrequire 0 <= y < 3",
        "input x in [1, 2]\nlet y = x\nrequire 0 <= y and y < 3",
    );
    same(
        "input x in [1, 2]\nlet y = x\nrequire 3 > y > x - 1 > -1",
        "input x in [1, 2]\nlet y = x\nrequire 3 > y and y > x - 1 and x - 1 > -1",
    );
    assert_eq!(
        refused("input x in [1, 2]\nlet y = x\nrequire 0 < y > 1"),
        [
            "these two comparisons do not go the same way | write them one by one: `a < b and b != c`"
        ]
    );
}

#[test]
fn what_cannot_be_written_out_is_refused_with_the_reason() {
    for (body, expected) in [
        (
            "const a = b\nlet y = 1",
            "`a` is a constant, and `b` is not one",
        ),
        (
            "input x in [0, 1]\nconst a = x\nlet y = 1",
            "`a` is a constant, and `x` is not one",
        ),
        (
            "fn f(a) = a + x\ninput x in [0, 1]\nlet y = f(x)",
            "the function `f` does not know `x`",
        ),
        (
            "fn f(a) = f(a)\ninput x in [0, 1]\nlet y = f(x)",
            "`f` calls itself",
        ),
        (
            "fn f(a, b) = a\ninput x in [0, 1]\nlet y = f(x)",
            "`f` takes 2 arguments, found 1",
        ),
        (
            "fn f(a, a) = a\nlet y = f(1, 2)",
            "`f` has two arguments called `a`",
        ),
        (
            "fn sin(a) = a\nlet y = sin(1)",
            "`sin` is a function of the language already",
        ),
        (
            "const c = 1\ninput c in [0, 1]\nlet y = c",
            "`c` is defined twice",
        ),
        (
            "fn f(m : kg) = m\ninput x : g in [0, 1]\nlet y = f(x)",
            "the argument `m` of `f` mixes kg and g",
        ),
        (
            "fn f(m : kg) : N = m\ninput x : kg in [0, 1]\nlet y = f(x)",
            "the value of `f` mixes",
        ),
        (
            "input n : count in [1, 9]\nlet y = sum(k in 1..n : k)",
            "the ends of a sum are whole numbers",
        ),
        ("let y = sum(k in 1..5000 : k)", "has at most 1000 terms"),
        (
            "fn a(x) = x + x + x + x\nfn b(x) = a(a(a(a(x))))\ninput x in [0, 1]\nlet y = b(b(b(x)))",
            "written out, the functions and sums have more than",
        ),
        ("let y = factorial(5)", "| n! is `product(k in 1..n : k)`"),
        ("let y = log(5)", "| `ln` is the natural logarithm"),
        ("let y = sqr(5)", "| did you mean `sqrt`?"),
    ] {
        let found = refused(body);
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert!(found[0].contains(expected), "{body}: {found:?}");
    }
}

#[test]
fn a_mistake_inside_a_function_shows_the_call_too() {
    let text = "model m \"\" {\nfn f(a) = a + 1 s\ninput x : m in [0, 1]\nlet y = f(x)\n}\n";
    let compiled = compile("t.ap", text);
    let shown = compiled.diagnostics.render_all(&Source::new("t.ap", text));
    assert!(
        shown.contains("t.ap:2:") && shown.contains("t.ap:4:"),
        "{shown}"
    );
    assert!(shown.contains("in this call of `f`"), "{shown}");
}
