//! The bound of the rounding errors is a claim about every input: none may be further off.

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_numerics::{dd::Dd, reference, rng::Rng};
use aporia_proof::{Limits, Method, Reading, largest_rounding_error, prove};
use aporia_runtime::{ExecConfig, interp};

fn model(text: &str) -> Model {
    let compiled = compile("test.ap", text);
    assert!(!compiled.diagnostics.has_errors(), "{text}");
    compiled.model
}

/// How far the interpreter's last output is from the reference, which has 106 binary digits.
fn off(model: &Model, x: &[f64]) -> f64 {
    let at = model.outputs.len() - 1;
    let ran = interp::run(model, x, ExecConfig::default()).outputs[at];
    let real = reference::evaluate(model, x, 1_000_000).outputs[at];
    real.sub(Dd::from_f64(ran)).to_f64().abs()
}

/// The largest distance among some points, and the bound.
fn compared(text: &str, points: usize, rng: &mut Rng) -> Option<(f64, f64)> {
    let model = model(text);
    let bound = largest_rounding_error(&model, 0, 300).unwrap()?;
    let mut most = 0.0_f64;
    for _ in 0..points {
        let x: Vec<f64> = model
            .params
            .iter()
            .map(|p| match p.domain {
                aporia_ir::Domain::Interval { lo, hi } => rng.range(lo, hi),
                aporia_ir::Domain::Choices(ref c) => c[0],
            })
            .collect();
        most = most.max(off(&model, &x));
    }
    assert!(
        most <= bound,
        "{text}: {most:e} was seen, and {bound:e} is the bound"
    );
    Some((most, bound))
}

const NEWTON: &str = "model m \"\" {\n input start in [1, 3]\n state x = start\n loop 6 {\n \
                      advance x = 0.5 * (x + 2 / x)\n }\n let root = x\n require root <= 2\n}\n";

/// A quarter of a million samples stay below the bound, and the bound is no empty promise.
fn sampled(text: &str) {
    let (most, bound) = compared(text, 250_000, &mut Rng::seeded(3)).expect("there is a bound");
    assert!(
        bound < 60.0 * most,
        "{text}: {most:e} was seen, and {bound:e} is the bound"
    );
}

#[test]
fn samples_of_newtons_iteration_stay_below_the_bound() {
    sampled(NEWTON);
}

#[test]
fn samples_of_simpsons_rule_stay_below_the_bound() {
    sampled(
        "model m \"\" {\n input a in [-1, 1]\n input b in [-1, 1]\n input c in [-1, 1]\n \
         let z = ((-a + b - c) + 4 * 0 + (a + b + c)) / 3 - 2 * b / 3\n require z <= 1\n}\n",
    );
}

#[test]
fn samples_of_a_cancellation_stay_below_the_bound() {
    sampled(
        "model m \"\" {\n input x in [0.5, 2]\n let z = (x * x - 1) / (x + 1) - x\n \
         require z <= 1\n}\n",
    );
}

#[test]
fn samples_of_a_root_near_zero_stay_below_the_bound() {
    let text = "model m \"\" {\n input x in [1, 1e8]\n let z = x - sqrt(x * x - 1)\n \
                require z <= 1\n}\n";
    compared(text, 250_000, &mut Rng::seeded(4)).expect("there is a bound, also at x = 1");
}

#[test]
fn a_difference_is_exact_only_between_numbers_of_about_the_same_size() {
    let differ = |x: &str, y: &str| {
        let text = format!(
            "model m \"\" {{\n input x in {x}\n input y in {y}\n let z = x - y\n \
             require z <= 100\n}}\n"
        );
        compared(&text, 20_000, &mut Rng::seeded(5)).unwrap()
    };
    // Sterbenz' lemma.
    assert_eq!(differ("[1.1, 1.9]", "[1, 2]"), (0.0, 0.0));
    assert_eq!(differ("[-1.9, -1.1]", "[-2, -1]"), (0.0, 0.0));
    for (x, y) in [
        ("[3, 9]", "[1, 1.2]"),
        ("[0.3, 0.4]", "[2.5, 3]"),
        ("[1, 2]", "[-1.5, -1]"),
    ] {
        assert!(
            differ(x, y).0 > 0.0,
            "{x} - {y} is rounded for some numbers"
        );
    }
}

#[test]
fn errors_that_cancel_are_not_added_up() {
    // Six steps of Newton's method are as exact as one.
    let bound = largest_rounding_error(&model(NEWTON), 0, 300)
        .unwrap()
        .unwrap();
    assert!(bound < 1e-15, "{bound:e}");
    // The machine finds the root as well, for every start.
    let text = NEWTON
        .replace("let root = x", "let root = abs(x - sqrt2)")
        .replace("root <= 2", "root <= 1e-6");
    let proof = prove(&model(&text), 0, Reading::Computed, Limits::default()).unwrap();
    assert!(proof.everywhere() && proof.methods.contains(&Method::Rounding));
}

#[test]
fn where_the_machine_has_no_number_there_is_no_bound() {
    let none = |body: &str| {
        let text =
            format!("model m \"\" {{\n input x in [0, 1000]\n {body}\n require z <= 1\n}}\n");
        assert_eq!(
            largest_rounding_error(&model(&text), 0, 200),
            Ok(None),
            "{body}"
        );
    };
    none("let z = exp(x)");
    none("let z = 1 / x");
    // The step of `floor` lies elsewhere for the two readings.
    none("let z = floor(x * 0.1)");
    assert!(largest_rounding_error(&model(NEWTON), 7, 200).is_err());
}

/// An expression of the four operations and the square root.
fn expression(rng: &mut Rng, depth: u32) -> String {
    if depth == 0 {
        return match rng.index(4) {
            0 => "x".into(),
            1 => "y".into(),
            2 => format!("{:.2}", rng.next_f64() * 5.0),
            _ => "(x - y)".into(),
        };
    }
    let a = expression(rng, depth - 1);
    let b = expression(rng, depth - 1);
    match rng.index(9) {
        0 | 1 => format!("({a} + {b})"),
        2 | 3 => format!("({a} - {b})"),
        4 | 5 => format!("({a} * {b})"),
        6 => format!("({a} / (1.5 + {b} * {b}))"),
        7 => format!("min({a}, {b})"),
        _ => format!("sqrt(abs({a}) + 0.1)"),
    }
}

#[test]
fn programs_put_together_at_random_stay_below_their_bounds() {
    let mut rng = Rng::seeded(44);
    let mut bounded = 0;
    for _ in 0..300 {
        let e = expression(&mut rng, 3);
        let text = if rng.next_f64() < 0.3 {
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
        bounded += u32::from(compared(&text, 400, &mut rng).is_some());
    }
    assert!(bounded > 250, "only {bounded} programs had a bound");
}
