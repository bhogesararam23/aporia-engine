//! `use`: another model as functions of its inputs (#276).

use aporia_dsl::lower::compile;
use aporia_ir::to_text;

const BEAM: &str = "\nmodel beam \"\" {\n use shape\n const k = 2\n input a : mm in [1, 2]\n input b : mm in [1, 2]\n \
    let area = shape.box(a, b)\n let both : mm^2 = k * area\n fn twice(x) = k * x\n state s = a\n \
    loop 2 {\n advance s = 2 * s\n }\n let after = s\n}\nmodel shape \"\" {\n fn box(p, q) = p * q\n}\n";

fn text(body: &str) -> String {
    format!("model m \"\" {{\n{body}\n}}\n{BEAM}")
}

/// The instructions of a model that compiles.
fn compiled(body: &str) -> String {
    let out = compile("m.ap", &text(body));
    assert!(!out.diagnostics.has_errors(), "{body}\n{}", out.diagnostics);
    let all = to_text(&out.model);
    let keep = |l: &&str| !l.starts_with("constraint") && !l.starts_with("doc");
    all.lines().filter(keep).collect::<Vec<_>>().join("\n")
}

#[test]
fn what_is_used_is_what_one_would_have_written() {
    let x = "input x : mm in [1, 3]\n";
    for (used, written) in [
        ("let y = beam.area(x, 2 mm)", "let y = x * 2 mm"),
        ("let y = beam.both(x, x)", "let y = 2 * (x * x)"),
        (
            "let y = beam.twice(x) + beam.k * x",
            "let y = 2 * x + 2 * x",
        ),
        // A constant and an input of this model with the names of others there.
        (
            "const k = 7\nlet y = beam.twice(x) + k * x",
            "let y = 2 * x + 7 * x",
        ),
        (
            "input a : mm in [1, 2]\nlet y = beam.area(x, a)",
            "input a : mm in [1, 2]\nlet y = x * a",
        ),
    ] {
        assert_eq!(
            compiled(&format!("use beam\n{x}{used}\nrequire y == y")),
            compiled(&format!("{x}{written}\nrequire y == y")),
            "{used}"
        );
    }
}

#[test]
fn what_cannot_be_used_is_refused_with_one_message_that_helps() {
    for (body, message, help) in [
        ("use beem", "there is no model `beem`", "heron_formula"),
        ("use m", "would use itself", ""),
        ("use beam\nuse beam", "used twice", ""),
        ("let y = beam.k", "is not used here", "`use beam`"),
        (
            "use beam\nlet y = beam.aera(1 mm, 1 mm)",
            "has no `aera`",
            "it has area, both, k, twice",
        ),
        ("use beam\nlet y = beam.after", "comes out of a state", ""),
        (
            "use beam\nlet y = beam.area",
            "needs its arguments",
            "beam.area(a, b)",
        ),
        (
            "use beam\nlet z = 1 m\nlet y = beam.area(z, z)",
            "the argument `a` of `beam.area` mixes mm and m",
            "to mm",
        ),
        (
            "use beam\nlet y = shape.box(1, 1)",
            "`shape` is not used here",
            "",
        ),
        ("let a.b = 1", "cannot be the name", "a dot"),
        ("loop 2 {\nuse beam\n}", "", ""),
    ] {
        let out = compile(
            "m.ap",
            &text(&format!("input x in [1, 3]\n{body}\nrequire x <= 3")),
        );
        let found = &out.diagnostics.items;
        assert!(!found.is_empty(), "{body} is not refused");
        assert!(
            found[0].is_error() && found[0].message.contains(message),
            "{body}: {}",
            out.diagnostics
        );
        assert!(
            found[0].help.as_deref().unwrap_or("").contains(help),
            "{body}: {}",
            out.diagnostics
        );
    }
}

#[test]
fn a_name_of_nature_there_is_no_quantity_here() {
    let behind = "\nmodel circle \"\" {\n input r in [0, 1]\n let area = pi * r^2\n}\n";
    let with = |body: &str| {
        let text = format!("model m \"\" {{\n use circle\n{body}\n}}\n{behind}");
        compile("m.ap", &text).diagnostics.to_string()
    };
    assert!(!with("input x in [0, 1]\nrequire circle.area(x) <= 4").contains("error"));
    let shown = with("input pi in [0, 1]\nrequire circle.area(pi) <= 4");
    assert!(
        shown.contains("`pi` is a constant of nature or of mathematics in `circle`"),
        "{shown}"
    );
}
