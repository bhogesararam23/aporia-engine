//! Rules with `or` and `implies`, conditions between the inputs, and ranges without an end (#274, #275).

use aporia_dsl::lower::compile;
use aporia_ir::{Claim, ConstraintKind, Model, Operand};
use aporia_numerics::rng::Rng;
use aporia_proof::{Limits, Method, Proof, Reading, Side, prove};
use aporia_runtime::{ExecConfig, interp};

fn model(body: &str) -> Model {
    let text = format!("model m \"\" {{\n{body}\n}}\n");
    let compiled = compile("test.ap", &text);
    let shown = format!("{text}\n{:?}", compiled.diagnostics);
    assert!(!compiled.diagnostics.has_errors(), "{shown}");
    compiled.model
}

fn proof(m: &Model, reading: Reading, boxes: usize) -> Proof {
    let limits = Limits {
        boxes,
        ..Limits::default()
    };
    prove(m, 0, reading, limits).unwrap()
}

#[test]
fn conditions_that_people_write_are_proven() {
    let square = "input x in [0, 10]\ninput y in [0, 10]\n";
    let cases = [
        // Known between the inputs, with equality at the border.
        format!("{square}assume x <= y\nrequire y^2 - x^2 >= 0"),
        format!("{square}assume x <= y\nrequire exp(-y) <= exp(-x)"),
        format!("{square}assume x < y\nrequire atan(x) < atan(y)"),
        format!("{square}assume x + y <= 10\nrequire x * y <= 25"),
        format!("{square}input z in [0, 10]\nassume x <= y and y <= z\nrequire x <= z"),
        // Chebyshev's sum inequality, for two.
        format!(
            "{square}input u in [0, 1]\ninput v in [0, 1]\nassume x <= y\nassume u <= v\n\
             require x * v + y * u <= x * u + y * v"
        ),
        // What is under Heron's root is not negative.
        "input a in [1, 2]\ninput b in [1, 2]\ninput c in [1, 2]\nassume a <= b + c\nassume b <= a + c\n\
         assume c <= a + b\nlet s = (a + b + c) / 2\nrequire s * (s - a) * (s - b) * (s - c) >= 0"
            .to_string(),
        // A value that exists because of what is given.
        format!("{square}assume x >= y\nlet r = sqrt(x - y)\nrequire r >= 0"),
        format!("{square}assume x > y\nrequire 1 / (x - y) > 0"),
        format!("{square}assume x + y <= 4\nrequire sqrt(4 - x - y) <= 2"),
        // Conditions that cannot be solved for an input.
        format!("{square}assume x * y >= 1\nrequire x * y >= 1"),
        format!("{square}assume x * y >= 1\nrequire 2 * x * y + x >= 2"),
        format!("{square}assume x * y >= 1\nrequire ln(x * y) >= 0"),
        format!("{square}assume x * y > 1\nrequire 1 / (x * y - 1) > 0"),
        format!("{square}assume x^2 + y^2 <= 4\nrequire sqrt(4 - x^2 - y^2) <= 2"),
        format!("{square}assume x^2 + y^2 < 4\nrequire 1 / sqrt(4 - x^2 - y^2) >= 0.5"),
        format!("{square}assume x^2 <= y\nrequire sqrt(y - x^2) >= 0"),
        // One of two.
        format!("{square}require x <= 6 or x >= 5"),
        format!("{square}require x <= y or y <= x"),
        format!("{square}require x > y implies x^2 > y^2"),
        format!("{square}require x * y == 0 implies x == 0 or y == 0"),
        format!("{square}require not (x > 3 and x < 2)"),
        "input n : count in [1, 40]\ninput m : count in [1, 40]\nrequire n^2 != 2 * m^2".to_string(),
        "input x in [-1, 1]\nrequire x > 0 implies ln(x) <= x - 1".to_string(),
        // Ends that are left out, and ends that are missing.
        "input x in (0, 1]\nrequire 1 / x >= 1".to_string(),
        "input x in (0, 1]\nrequire x > 0".to_string(),
        "input x in (0, 1)\nrequire x^2 < x".to_string(),
        "input x in (0, 1]\nrequire ln(x) <= 0".to_string(),
        "input x in [0, inf)\nrequire exp(-x) <= 1".to_string(),
        "input x in [0, inf)\nrequire (x + 1)^2 >= 4 * x".to_string(),
        "input x in (-inf, inf)\nrequire x^2 + 1 >= 2 * x".to_string(),
        "input x in (-inf, 0]\nrequire x^3 <= x^2".to_string(),
        "input x in (0, inf)\nrequire x + 1 / x >= 2".to_string(),
        // The means, for all numbers.
        "input x in (0, inf)\ninput y in (0, inf)\nrequire (x + y) / 2 >= sqrt(x * y)".to_string(),
        "input x in (0, inf)\ninput y in (0, inf)\nrequire 2 / (1 / x + 1 / y) <= sqrt(x * y)".to_string(),
        "input a in (0, inf)\ninput b in (0, inf)\ninput c in (0, inf)\nassume a < b + c and b < a + c and c < a + b\n\
         let s = (a + b + c) / 2\nrequire s * (s - a) * (s - b) * (s - c) > 0"
            .to_string(),
        "input x in [0, inf)\ninput y in [0, inf)\nrequire x^2 + y^2 >= 2 * x * y".to_string(),
    ];
    let mut open = Vec::new();
    for body in &cases {
        let p = proof(&model(body), Reading::Exact, 4000);
        if !p.everywhere() {
            open.push(format!(
                "{body}\n  {} {} {}",
                p.holds, p.broken, p.undecided
            ));
        }
    }
    assert!(
        open.is_empty(),
        "{} are open:\n{}",
        open.len(),
        open.join("\n")
    );
}

#[test]
fn a_rule_that_is_false_somewhere_is_not_proven() {
    let square = "input x in [0, 10]\ninput y in [0, 10]\n";
    for body in [
        format!("{square}assume x <= y\nrequire y <= x"),
        format!("{square}assume x <= y\nrequire x^2 - 2 * x * y + y^2 >= 0.01"),
        format!("{square}assume x <= y\nrequire x < y"),
        format!("{square}assume x + y <= 10\nrequire x * y <= 24.9"),
        format!("{square}require x <= 5 or x >= 6"),
        format!("{square}require x < y or y < x"),
        format!("{square}require x > 3 implies y > 3"),
        // A cosine is no root, although its square is known.
        "input x in [-30, -1]\ninput y in (0, 1)\nassume sin(x - y) >= x + y\nrequire atan(y / (x - y)) <= cos(x)".to_string(),
        "input x in [-2, 4]\nrequire sin(x) <= 2 * cos(x)".to_string(),
        "input x in (0, 1]\nrequire 1 / x <= 1e6".to_string(),
        "input x in (0, 1]\nrequire x >= 1e-9".to_string(),
        "input x in [0, inf)\nrequire x <= 1e30".to_string(),
        "input x in [0, inf)\nrequire x^2 >= x".to_string(),
        "input x in (-inf, inf)\nrequire x^3 >= -1e40".to_string(),
        "input n : count in [1, 40]\ninput m : count in [1, 40]\nrequire n^2 != 2 * m^2 + 1"
            .to_string(),
    ] {
        for reading in [Reading::Exact, Reading::Computed] {
            let p = proof(&model(&body), reading, 1500);
            assert!(!p.everywhere(), "{body} {reading:?}");
        }
    }
}

#[test]
fn an_assumption_nobody_meets_leaves_nothing_but_boxes_outside() {
    let m = model("input x in [0, 1]\ninput y in [2, 3]\nassume x > y\nrequire x > 100");
    let p = proof(&m, Reading::Exact, 100);
    assert!(p.everywhere() && p.outside == 1.0);
    let m = model("input x in [0, 1]\ninput y in [0, 1]\nassume x <= y\nrequire x <= y");
    let p = proof(&m, Reading::Exact, 100);
    assert!(p.everywhere() && p.outside < 1.0, "{}", p.outside);
    assert!(p.methods.contains(&Method::Given), "{:?}", p.methods);
}

/// Every processor has to cut the same boxes, and their shares have to add up, also of a range without an end.
#[test]
fn shares_are_numbers_and_the_same_on_every_processor() {
    let mut cuts = Vec::new();
    for body in [
        "input x in (-inf, inf)\ninput y in [0, inf)\nassume x <= y\nrequire x >= 0 implies abs(atan(x - y)) < x - y",
        "input x in (-inf, inf)\ninput y in [0, inf)\nrequire x >= 3 or atan(x) <= 1",
        "input x in [0, inf)\ninput y in (0, 1)\nassume x > 2\nrequire y * exp(-x) <= 0.1",
    ] {
        for reading in [Reading::Exact, Reading::Computed] {
            let p = proof(&model(body), reading, 60);
            let total = p.holds + p.broken + p.undecided;
            assert!((total - 1.0).abs() < 1e-9, "{body} {reading:?}: {total}");
            cuts.push(p.parts.len());
        }
    }
    // What x86-64 gives. AArch64 has to give the same.
    assert_eq!(cuts, [56, 45, 51, 32, 39, 40]);
}

struct Truth {
    /// The rule holds, or the inputs are none of the model's.
    fine: bool,
    /// How near the closest comparison was to going the other way.
    margin: f64,
}

/// What the interpreter says at a point.
fn truth(m: &Model, x: &[f64]) -> Truth {
    let out = interp::run(m, x, ExecConfig::default());
    let read = |o: &Operand| match o {
        Operand::Lit(l) => l.as_f64().unwrap_or(f64::NAN),
        Operand::Param(i) => x[*i as usize],
        Operand::Node(id) => out.rule_values.iter().find(|(n, _)| n == id).unwrap().1,
        Operand::Slot(_) => unreachable!(),
    };
    let mut margin = f64::INFINITY;
    let mut one = |c: &Claim| {
        let [l, r] = c.operands().map(&read);
        let own = (l - r).abs() / l.abs().max(r.abs()).max(1e-3);
        margin = margin.min(if own.is_finite() { own } else { 0.0 });
        c.holds(l, r)
    };
    let rule = match &m.constraints[0].kind {
        ConstraintKind::Any { of } => of.iter().map(&mut one).fold(false, |a, b| a | b),
        ConstraintKind::Cmp {
            lhs,
            cmp,
            rhs,
            tolerance,
        } => one(&Claim {
            lhs: *lhs,
            cmp: *cmp,
            rhs: *rhs,
            tolerance: *tolerance,
            negated: false,
        }),
        ConstraintKind::Finite { .. } => unreachable!(),
    };
    let met = m
        .assumptions
        .iter()
        .map(|a| one(&a.claim))
        .fold(true, |a, b| a & b);
    if out.flags.nan || out.flags.inf {
        margin = 0.0;
    }
    Truth {
        fine: rule || !met,
        margin,
    }
}

fn somewhere(side: &Side, rng: &mut Rng) -> f64 {
    let (lo, hi) = (side.range.lo, side.range.hi);
    match (lo.is_finite(), hi.is_finite()) {
        (true, true) => (lo + (hi - lo) * rng.next_f64()).clamp(lo, hi),
        (true, false) => lo + (rng.next_f64() * 20.0).exp() - 1.0,
        (false, true) => hi - (rng.next_f64() * 20.0).exp() + 1.0,
        _ => (rng.next_f64() - 0.5) * 1e6,
    }
}

fn term(rng: &mut Rng, depth: u32) -> String {
    if depth == 0 {
        return match rng.index(4) {
            0 => "x".into(),
            1 => "y".into(),
            2 => format!("{:.1}", rng.next_f64() * 3.0),
            _ => "(x - y)".into(),
        };
    }
    let a = term(rng, depth - 1);
    if rng.index(3) == 0 {
        let f = ["sqrt", "exp", "ln", "sin", "atan", "abs", "tanh", "cbrt"][rng.index(8)];
        return format!("{f}({a})");
    }
    let b = term(rng, depth - 1);
    let op = ["+", "-", "*", "/", "+", "*"][rng.index(6)];
    format!("({a} {op} {b})")
}

/// Every form there is, put together at random and tried at the points of every part.
#[test]
fn random_conditions_are_never_contradicted() {
    let mut rng = Rng::seeded(274);
    let ranges = [
        "[0, 2]",
        "[-1, 2]",
        "(0, 2]",
        "(-1, 1)",
        "[0, inf)",
        "(0, inf)",
        "(-inf, inf)",
        "(-inf, 1]",
        "[1, 3)",
        "[-2, 0)",
    ];
    let (mut decided, mut compared, mut given, mut outside) = (0, 0, 0, 0);
    for _ in 0..700 {
        let comparison = |rng: &mut Rng, depth| {
            let op = ["<", "<=", ">", ">="][rng.index(4)];
            let other = u32::from(rng.next_f64() < 0.3);
            format!("{} {op} {}", term(rng, depth), term(rng, other))
        };
        let (a, b, c) = (
            comparison(&mut rng, 1),
            comparison(&mut rng, 2),
            comparison(&mut rng, 1),
        );
        let rule = match rng.index(6) {
            0 | 1 => b,
            2 => format!("{a} or {b}"),
            3 => format!("{a} implies {b}"),
            4 => format!("{a} and {c} implies {b}"),
            _ => format!("not ({a}) or {b}"),
        };
        let assumed = match rng.index(4) {
            0 => "assume x <= y\n".to_string(),
            1 => "assume x + y < 2\n".to_string(),
            2 => format!("assume {}\n", comparison(&mut rng, 1)),
            _ => String::new(),
        };
        let range = |rng: &mut Rng| ranges[rng.index(ranges.len())];
        let body = format!(
            "input x in {}\ninput y in {}\n{assumed}let z = x + y\nrequire {rule}",
            range(&mut rng),
            range(&mut rng)
        );
        let compiled = compile("t.ap", &format!("model m \"\" {{\n{body}\n}}\n"));
        if compiled.diagnostics.has_errors() {
            continue;
        }
        let m = compiled.model;
        for reading in [Reading::Exact, Reading::Computed] {
            let p = proof(&m, reading, 120);
            let total = p.holds + p.broken + p.undecided;
            assert!((total - 1.0).abs() < 1e-6, "{body}: {total}");
            decided += u32::from(p.holds + p.broken > 0.5);
            given += u32::from(p.methods.contains(&Method::Given));
            outside += u32::from(p.outside > 0.0);
            for part in p.parts.iter().filter(|p| p.verdict.is_some()) {
                for _ in 0..4 {
                    let at: Vec<f64> = part.sides.iter().map(|s| somewhere(s, &mut rng)).collect();
                    let seen = truth(&m, &at);
                    if reading == Reading::Exact && seen.margin < 1e-9 {
                        continue;
                    }
                    // Broken means broken for each input the model is about.
                    let met = aporia_runtime::meets(&m, &at);
                    if part.verdict == Some(false) && !met {
                        assert_eq!(reading, Reading::Computed, "{body}\nat {at:?}");
                        continue;
                    }
                    compared += 1;
                    assert_eq!(
                        Some(seen.fine),
                        part.verdict,
                        "{body}\n{reading:?} at {at:?} in {:?}",
                        part.sides
                    );
                    assert!(!part.outside || !met, "{body}\nat {at:?} is not outside");
                }
            }
        }
    }
    println!(
        "{decided} decided, {compared} compared, {given} by substitution, {outside} with a part outside"
    );
    assert!(
        decided > 500 && compared > 30_000 && outside > 50,
        "{decided} {compared} {outside}"
    );
}
