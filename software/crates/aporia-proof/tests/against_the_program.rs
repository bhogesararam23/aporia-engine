//! What is proven for a box has to be true at every point of it that anybody tries.
//!
//! Three sources of programs: the corpus, whose answers were derived by hand; a list written to meet
//! every operation; and programs put together at random, which meet the combinations nobody thought of.

use aporia_dsl::lower::compile;
use aporia_ir::{CmpOp, ConstraintKind, Model, Operand};
use aporia_numerics::rng::Rng;
use aporia_proof::{Limits, Proof, Reading, prove};
use aporia_runtime::{ExecConfig, interp};

fn model(text: &str) -> Model {
    let compiled = compile("test.ap", text);
    assert!(
        !compiled.diagnostics.has_errors(),
        "{text}\n{:?}",
        compiled.diagnostics
    );
    compiled.model
}

/// Both sides of a rule at one point, or the value a `finite` rule asks about.
fn sides(model: &Model, rule: usize, x: &[f64]) -> (f64, f64) {
    let out = interp::run(model, x, ExecConfig::default());
    let read = |o: &Operand| match o {
        Operand::Lit(l) => l.as_f64().unwrap_or(f64::NAN),
        Operand::Param(i) => x[*i as usize],
        Operand::Node(id) => {
            let found = out.rule_values.iter().find(|(n, _)| n == id);
            found.expect("a rule's operand is recorded").1
        }
        Operand::Slot(_) => {
            let named = model.outputs.iter().position(|out| out.value == *o);
            out.outputs[named.expect("a state a rule reads is an output")]
        }
    };
    match &model.constraints[rule].kind {
        ConstraintKind::Cmp { lhs, rhs, .. } => (read(lhs), read(rhs)),
        ConstraintKind::Finite { value } => (read(value), 0.0),
        ConstraintKind::Any { .. } => unreachable!("see conditions.rs"),
    }
}

/// What the interpreter says about the rule at a point, and how close it was.
fn holds(model: &Model, rule: usize, x: &[f64]) -> (bool, f64) {
    let (l, r) = sides(model, rule, x);
    match &model.constraints[rule].kind {
        ConstraintKind::Cmp { cmp, tolerance, .. } => {
            let tolerance = if *cmp == CmpOp::EqApprox && *tolerance == 0.0 {
                1e-9
            } else {
                *tolerance
            };
            let margin = (l - r).abs() / l.abs().max(r.abs()).max(f64::MIN_POSITIVE);
            (cmp.holds(l, r, tolerance), margin)
        }
        ConstraintKind::Finite { .. } => (l.is_finite(), 1.0),
        ConstraintKind::Any { .. } => unreachable!("see conditions.rs"),
    }
}

/// Points of a part: its corners, and some inside.
fn points(proof: &Proof, part: usize, rng: &mut Rng) -> Vec<Vec<f64>> {
    let sides = &proof.parts[part].sides;
    let mut out = vec![
        sides.iter().map(|s| s.range.lo).collect(),
        sides.iter().map(|s| s.range.hi).collect(),
    ];
    for _ in 0..3 {
        let inside = |s: &aporia_proof::Side| {
            let v = s.range.lo + s.range.width() * rng.next_f64();
            let v = if s.whole { v.round() } else { v };
            v.clamp(s.range.lo, s.range.hi)
        };
        out.push(sides.iter().map(inside).collect());
    }
    out
}

/// Try the points of up to `most` parts, and return how many were compared.
fn check(name: &str, model: &Model, rule: usize, proof: &Proof, most: usize, rng: &mut Rng) -> u32 {
    let mut compared = 0;
    let every = (proof.parts.len() / most).max(1);
    for i in (0..proof.parts.len()).step_by(every) {
        let Some(verdict) = proof.parts[i].verdict else {
            continue;
        };
        for x in points(proof, i, rng) {
            let (found, margin) = holds(model, rule, &x);
            // The interpreter rounds. It is a witness about the real numbers only where the two
            // sides are far enough apart for that not to matter.
            // An overflow says nothing about them either: e^1000 is a real number.
            let (l, r) = self::sides(model, rule, &x);
            // Nor does a NaN on the way: the square root of -1 does not exist, and the machine's `max`
            // quietly drops it.
            let ran = interp::run(model, &x, ExecConfig::default());
            let strange = l.is_infinite() || r.is_infinite() || ran.flags.nan || ran.flags.inf;
            if proof.reading == Reading::Exact && (margin.is_nan() || margin < 1e-9 || strange) {
                continue;
            }
            compared += 1;
            assert_eq!(
                found,
                verdict,
                "{name}, {:?}: proven {verdict} for {:?}, but at {x:?} the sides are {:?}",
                proof.reading,
                proof.parts[i].sides,
                self::sides(model, rule, &x)
            );
        }
    }
    compared
}

/// The parts are the domain: their shares add up to one, and none was dropped.
fn complete(name: &str, proof: &Proof) {
    let total = proof.holds + proof.broken + proof.undecided;
    assert!((total - 1.0).abs() < 1e-6, "{name}: {total}");
}

fn limits(boxes: usize) -> Limits {
    Limits {
        boxes,
        ..Limits::default()
    }
}

#[test]
fn nothing_proven_about_the_corpus_is_contradicted_by_running_it() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks");
    let mut rng = Rng::seeded(7);
    let (mut models, mut compared) = (0, 0);
    for family in std::fs::read_dir(root).unwrap().flatten() {
        if family.file_name() == "archives" || !family.path().is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(family.path()).unwrap().flatten() {
            let Ok(text) = std::fs::read_to_string(entry.path().join("model.ap")) else {
                continue;
            };
            let compiled = compile("model.ap", &text);
            if compiled.diagnostics.has_errors() {
                continue;
            }
            let name = entry.path().display().to_string();
            models += 1;
            for rule in 0..compiled.model.constraints.len() {
                for reading in [Reading::Exact, Reading::Computed] {
                    let proof = prove(&compiled.model, rule, reading, limits(1500)).unwrap();
                    complete(&name, &proof);
                    // This one loses all its digits, so its results say nothing about the exact ones.
                    if reading == Reading::Exact && name.ends_with("quadratic_small_root") {
                        continue;
                    }
                    compared += check(&name, &compiled.model, rule, &proof, 200, &mut rng);
                }
            }
        }
    }
    assert!(models > 35, "only {models} corpus models were found");
    assert!(compared > 10_000, "only {compared} points were compared");
}

#[test]
fn every_operation_keeps_its_promise() {
    let mut rng = Rng::seeded(11);
    let expressions = [
        "sqrt(x) + y",
        "cbrt(x) * y",
        "exp(x) - y",
        "ln(x + 1) * y",
        "log2(x + 2)",
        "log10(x * x + 1)",
        "sin(3 * x) + cos(y)",
        "tan(x / 2)",
        "asin(x / 4) + y",
        "acos(y / 3)",
        "atan(x * y)",
        "sinh(x) - cosh(y)",
        "tanh(x - y)",
        "floor(x) + y",
        "ceil(x * y)",
        "round(2 * x)",
        "trunc(x) * y",
        "atan2(y, x)",
        "atan2(x, y - 3)",
        "hypot(x, y)",
        "min(x, y)",
        "max(x, y * y)",
        "pow(x + 3, y)",
        "pow(x, 3)",
        "x^2 - y^3",
        "clamp(x, -1, 1) + y",
        "lerp(x, y, 0.3)",
        "fma(x, y, 1)",
        "x % 2 + y",
        "(x - 5) % 3 + y",
        "x % (y * y + 1)",
        "(x + y) * (x + y) - 4 * x * y",
        "x ^ 3 - x * x * x + y",
        "(x - 2 * y) / 3 + y * 2 / 3",
        "-(x * y) + 2 * y * x + x",
        "(x + 1) * (x - 1) - x * x + y",
        "abs(x) - abs(y)",
        "x / y",
        "1 / (x * x + 0.1)",
        "x - x * x",
        "ln(x)",
        "sqrt(x * y)",
        "exp(300 * x)",
        "exp(x) / exp(y)",
    ];
    let mut compared = 0;
    for expression in expressions {
        let text = format!(
            "model m \"\" {{\n input x in [-2, 3]\n input y in [-1, 2]\n let z = {expression}\n \
             require z < 0.7\n require z >= -1.3\n require finite(z)\n}}\n"
        );
        let m = model(&text);
        for rule in 0..3 {
            for reading in [Reading::Exact, Reading::Computed] {
                let proof = prove(&m, rule, reading, limits(400)).unwrap();
                complete(expression, &proof);
                // In the real numbers "finite" means "exists", and a large number is one.
                if rule == 2 && reading == Reading::Exact && expression.contains("exp") {
                    continue;
                }
                compared += check(expression, &m, rule, &proof, 150, &mut rng);
            }
        }
    }
    assert!(compared > 20_000, "only {compared} points were compared");
}

/// An expression of `x` and `y`, `depth` operations deep.
fn expression(rng: &mut Rng, depth: u32) -> String {
    let pick = |rng: &mut Rng, n: usize| rng.index(n);
    if depth == 0 {
        return match pick(rng, 4) {
            0 => "x".into(),
            1 => "y".into(),
            2 => format!("{:.2}", rng.next_f64() * 5.0),
            _ => "(x - y)".into(),
        };
    }
    let a = expression(rng, depth - 1);
    if pick(rng, 3) == 0 {
        let f = [
            "sqrt", "exp", "ln", "sin", "cos", "atan", "tanh", "abs", "cbrt", "floor", "cosh",
            "tan",
        ][pick(rng, 12)];
        return format!("{f}({a})");
    }
    let b = expression(rng, depth - 1);
    match pick(rng, 8) {
        0 | 1 => format!("({a} + {b})"),
        2 | 3 => format!("({a} - {b})"),
        4 | 5 => format!("({a} * {b})"),
        6 => format!("({a} / {b})"),
        _ => format!("max({a}, {b})"),
    }
}

#[test]
fn programs_put_together_at_random_are_never_contradicted() {
    let mut rng = Rng::seeded(2026);
    let (mut compared, mut decided) = (0, 0);
    for _ in 0..400 {
        let depth = 2 + u32::from(rng.next_f64() < 0.5);
        let e = expression(&mut rng, depth);
        let loop_too = rng.next_f64() < 0.3;
        let text = if loop_too {
            format!(
                "model m \"\" {{\n input x in [-1.5, 2]\n input y in [0, 1.2]\n state s = x\n \
                 loop 5 {{\n advance s = s - 0.3 * s * y + {e} * 0.1\n }}\n let z = s\n \
                 require z < 0.6\n}}\n"
            )
        } else {
            format!(
                "model m \"\" {{\n input x in [-1.5, 2]\n input y in [0, 1.2]\n let z = {e}\n \
                 require z < 0.6\n}}\n"
            )
        };
        let compiled = compile("test.ap", &text);
        if compiled.diagnostics.has_errors() || compiled.model.constraints.is_empty() {
            continue;
        }
        for reading in [Reading::Exact, Reading::Computed] {
            let proof = prove(&compiled.model, 0, reading, limits(150)).unwrap();
            complete(&text, &proof);
            decided += u32::from(proof.holds + proof.broken > 0.5);
            compared += check(&text, &compiled.model, 0, &proof, 60, &mut rng);
        }
    }
    assert!(
        decided > 400,
        "only {decided} proofs decided half their domain"
    );
    assert!(compared > 40_000, "only {compared} points were compared");
}

/// The derivative of `ln(y / (x - y))` was that of `ln(y)`, and a rule was decided at the wrong end (#296).
#[test]
fn functions_of_quotients_are_never_contradicted() {
    let mut rng = Rng::seeded(296);
    let above = ["x", "y", "1", "x + y", "-y", "2 * x"];
    let below = ["x - y", "x", "y", "x + y", "x * y", "3 - y", "x^2 + 1"];
    let functions = ["ln", "exp", "sqrt", "atan", "sin", "tanh", "log10", "sinh"];
    let mut compared = 0;
    for (i, a) in above.iter().enumerate() {
        for (j, b) in below.iter().enumerate() {
            for (k, f) in functions.iter().enumerate() {
                let other = ["x", "y", "0.4", "x - 2 * y", "-0.3 * y"][(i + j + k) % 5];
                let m = model(&format!(
                    "model m \"\" {{\n input x in [0.9, 1.4]\n input y in [0.2, 0.8]\n \
                     let z = {f}(({a}) / ({b}))\n require z > {other}\n}}\n"
                ));
                let p = prove(&m, 0, Reading::Exact, limits(200)).unwrap();
                compared += check(
                    &format!("{f}({a} / ({b})) > {other}"),
                    &m,
                    0,
                    &p,
                    100,
                    &mut rng,
                );
            }
        }
    }
    assert!(compared > 20_000, "only {compared} points were compared");
}
