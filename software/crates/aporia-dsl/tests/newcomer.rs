//! Forty small models, written the way somebody writes who knows mathematics or physics and has read no
//! documentation (#272). Six of them worked when they were tried first. Each has to work now, or be refused
//! with one message, at the right line, that says what to write instead.

use aporia_dsl::lower::compile;
use aporia_dsl::span::Source;

enum Outcome {
    Works,
    /// The line in the body (1 is the first below `model`), a part of the message, and a part of the help.
    Refused(usize, &'static str, &'static str),
}
use Outcome::{Refused, Works};

#[rustfmt::skip]
const MODELS: [(&str, Outcome); 40] = [
    ("", Refused(0, "observes nothing", "")),
    ("input x in [0, 1]\nlet y = x\nrequire y <= 1", Works),
    ("input x in [-1, 1]\nlet y = if x > 0 { x } else { -x }\nrequire y >= 0", Refused(2, "expected `then`", "then a else b")),
    ("input x in [-1, 1]\nlet y = x > 0 ? x : -x\nrequire y >= 0", Refused(2, "`?`", "if a < b then x else y")),
    ("input x in [-1, 1]\nlet y = select(x > 0, x, -x)\nrequire y >= 0", Refused(2, "`select`", "if a < b then x else y")),
    ("fn f(a) = a * a\ninput x in [-1, 1]\nlet y = f(x)\nrequire y >= 0", Works),
    ("input x in [0, 1]\nlet v = [x, 2*x]\nlet y = 1\nrequire y >= 0", Refused(2, "found `[`", "a name of its own")),
    ("input x in [1, 2]\nstate a = x\nwhile a > 0.1 {\nadvance a = a / 2\n}\nlet b = a\nrequire b < 1", Refused(3, "`while`", "loop 100 {")),
    ("input x in [1, 2]\nstate a = x\nfor i in 1..10 {\nadvance a = a + i\n}\nlet b = a\nrequire b > 1", Refused(3, "`for`", "loop k in 1..10")),
    ("input x in [1, 2]\nstate a = 0.0\nloop 10 {\nadvance a = a + index\n}\nlet b = a\nrequire b > 1", Refused(4, "`index` is not defined", "")),
    ("input d : km in [1, 2]\nlet y = d\nrequire y <= 2 km", Works),
    ("input d : m in [1, 2]\nlet y = d + 3 m\nrequire y <= 5 m", Works),
    ("input t : degC in [0, 100]\nlet y = t\nrequire y <= 100", Refused(1, "`degC` cannot be used", "")),
    ("input t : h in [0, 1]\nlet y : s = t\nrequire y <= 3600", Refused(2, "mixes s and h, a factor of 3600", "(... to s)")),
    ("input t : mm in [0, 1]\nlet y = t\nrequire y <= 1", Works),
    ("input v : vec3 in [0, 1]\nlet y = v\nrequire y <= 2", Refused(1, "`vec3` is not a unit", "")),
    ("input x in [0, 1]\nlet y = abs(x + 1i)\nrequire y >= 1", Refused(2, "`i` is not a unit", "no complex numbers")),
    ("input x in [0, 1]\nlet y = integral(t, 0, x, t*t)\nrequire y >= 0", Refused(2, "`integral`", "`flow`")),
    ("input n : count in [1, 10]\nlet y = sum(k, 1, n, k)\nrequire y >= 1", Refused(2, "`sum`", "sum(k in 1..10")),
    ("input x in [0, 1]\nlet y = diff(x*x, x)\nrequire y >= 0", Refused(2, "`diff` is not a function", "")),
    ("input x, y in [0, 1]\nlet z = 1\nrequire z <= 2", Refused(1, "found `,`", "a line of its own")),
    ("input x in [0, 1]\ninput y in [0, 1]\nassume x <= y\nlet z = y - x\nrequire z >= 0", Refused(3, "`assume`", "let b = a + d")),
    ("import units\ninput x in [0, 1]\nlet z = x\nrequire z >= 0", Refused(1, "`import`", "one model")),
    ("const g = 9.81\ninput x in [0, 1]\nlet z = x*g\nrequire z >= 0", Works),
    ("input x in [0, 1]\nlet z = x\nrequire 0 <= z <= 1", Works),
    ("input x in [0, 1]\nlet z = x\nrequire x > 0.5 implies z > 0.4", Refused(3, "`implies`", "if c then a else b")),
    ("input x in [0, 1]\nlet z = x\nrequire z < 0.6 or z > 0.4", Refused(3, "`or` is not supported", "")),
    ("input θ in [0, 1]\nlet Δt = theta\nrequire Delta_t ≥ 0", Works),
    ("input x in [0, 1]\nlet z = x**2\nlet y = x² · 2 − 1\nrequire z >= 0", Works),
    ("input x in [0, 1]; let z = x; require z >= 0", Works),
    ("input x in [0, 1]\nrequire x*x <= 1", Works),
    ("input speed in [0, 1]\nlet z = sped * 2\nrequire z <= 2", Refused(2, "`sped` is not defined", "`speed`")),
    ("input x in [0, 1]\nlet z = x * exp(-1)\nrequire z <= 2", Works),
    ("input x in [0, 1]\nlet z = x + 1/3\nrequire z <= 2", Works),
    ("input x in (0, 1]\nlet z = 1\nrequire z <= 1", Refused(1, "expected a domain", "a little above")),
    ("input x in [0, inf]\nlet z = exp(-x)\nrequire z <= 1", Refused(0, "unbounded domain", "")),
    ("input x in [0, 1]\nlet z = x\nrequire z = x", Refused(3, "found `=`", "`==`")),
    ("input x in [1, 2]\nlet z = log(x)\nrequire z >= 0", Refused(2, "`log`", "natural logarithm")),
    ("input x in [1, 2]\nlet z = gama(x)\nrequire z >= 0", Refused(2, "`gama` is not a function", "")),
    ("input on : bool\nlet z = 1.0\nrequire z >= 0", Refused(1, "expected `in`", "{0, 1}")),
];

#[test]
fn each_model_works_or_is_told_what_to_write() {
    let mut wrong = Vec::new();
    let mut works = 0;
    for (number, (body, expected)) in MODELS.iter().enumerate() {
        let text = format!("model m \"\" {{\n{body}\n}}\n");
        let compiled = compile("m.ap", &text);
        let source = Source::new("m.ap", &text);
        let found = &compiled.diagnostics.items;
        let shown = compiled.diagnostics.render_all(&source);
        let fine = match expected {
            Works => {
                works += 1;
                found.is_empty()
            }
            Refused(line, message, help) => {
                found.len() == 1
                    && found[0].is_error()
                    && found[0].message.contains(message)
                    && found[0].help.as_deref().unwrap_or("").contains(help)
                    && source.line_col(found[0].labels[0].span.start).0 == *line
            }
        };
        if !fine {
            wrong.push(format!("{}:\n{body}\n{shown}", number + 1));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of 40 are not right\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert_eq!(works, 13);
}

#[test]
fn a_letter_that_only_looks_like_one_is_refused() {
    // A Cyrillic а.
    let text = "model m \"\" {\ninput \u{430} in [0, 1]\nlet y = 1\n}\n";
    let found = compile("m.ap", text).diagnostics;
    assert!(found.has_errors());
    assert!(
        found.items[0].message.contains("cannot stand in a model"),
        "{found}"
    );
}

#[test]
fn a_warning_points_at_what_it_is_about() {
    let text = "model m \"\" {\ninput x in [0, 1]\nlet y = x\nlet z = 2.0 ^ x + floor(3 km)\n}\n";
    let compiled = compile("m.ap", text);
    let source = Source::new("m.ap", text);
    for found in &compiled.diagnostics.items {
        let (line, _) = source.line_col(found.labels[0].span.start);
        assert_eq!(line, 3, "{}", found.render(&source));
    }
}
