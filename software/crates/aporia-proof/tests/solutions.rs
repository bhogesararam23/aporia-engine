//! How many solutions an equation has, compared with what is known about it.

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_numerics::rng::Rng;
use aporia_proof::{Limits, Proof, Reading, applies, prove};
use aporia_runtime::{ExecConfig, interp};

fn model(text: &str) -> Model {
    let text = format!("model m \"\" {{\n{text}\n}}\n");
    let compiled = compile("test.ap", &text);
    let errors = &compiled.diagnostics;
    assert!(!errors.has_errors(), "{text}\n{errors}");
    compiled.model
}

fn proof(text: &str) -> Proof {
    rule(text, 0)
}

fn rule(text: &str, rule: usize) -> Proof {
    let limits = Limits {
        boxes: 1500,
        ..Limits::default()
    };
    prove(&model(text), rule, Reading::Exact, limits).expect("the domain is bounded")
}

#[test]
fn keplers_equation_has_one_solution_on_every_ellipse() {
    let text = "input mean in [0, 6.283185307179586]\n input e in [0, 0.95]\n let r = 1 - e\n \
                solve x in [0, 6.283185307179586] : x - e * sin(x) = mean";
    assert!(proof(text).everywhere());
    // Beyond the ellipse it can have three.
    let wide = text
        .replace("[0, 0.95]", "[0, 3]")
        .replace("[0, 6.283185307179586] :", "[-9, 9] :");
    let p = proof(&wide);
    assert!(p.broken > 0.1 && p.holds > 0.3, "{} {}", p.holds, p.broken);
}

#[test]
fn a_cubic_has_three_solutions_where_its_discriminant_is_positive() {
    let p = proof(
        "input p in [-3, 0]\n input q in [-2, 2]\n let s = p + q\n \
         solve x in [-4, 4] : x ^ 3 + p * x + q = 0 has 3 solutions",
    );
    assert!((p.holds - 0.4).abs() < 0.02 && (p.broken - 0.6).abs() < 0.02);
    for part in &p.parts {
        let (p, q) = (part.sides[0].range, part.sides[1].range);
        for (p, q) in [
            (p.lo, q.lo),
            (p.hi, q.hi),
            (p.lo, q.hi),
            (p.midpoint(), q.midpoint()),
        ] {
            let discriminant = -4.0 * p.powi(3) - 27.0 * q.powi(2);
            match part.verdict {
                Some(true) => assert!(discriminant > 0.0, "{p} {q}"),
                Some(false) => assert!(discriminant <= 0.0, "{p} {q}"),
                None => {}
            }
        }
    }
}

#[test]
fn ends_and_units() {
    let count = |text: &str| {
        let p = proof(&format!("input a in [1, 2]\n let b = a\n {text}"));
        (p.everywhere(), p.broken)
    };
    assert_eq!(count("solve x in [0, 2] : x ^ 2 = a"), (true, 0.0));
    assert_eq!(
        count("solve x in [-2, 2] : x ^ 2 = a has 2 solutions"),
        (true, 0.0)
    );
    assert_eq!(
        count("solve x in [-2, 2] : x ^ 2 = -a has 0 solutions"),
        (true, 0.0)
    );
    assert_eq!(count("solve x in [-2, 2] : x ^ 2 = a"), (false, 1.0));
    // At the very end of the range, for every a.
    assert_eq!(count("solve x in [0, 5] : a * x = 0"), (true, 0.0));
    // It leaves the range at a = 1.5, so half of the inputs have none.
    let p = proof("input a in [1, 2]\n let b = a\n solve x in [0, 1.5] : x = a has 0 solutions");
    assert!(
        (p.holds - 0.5).abs() < 1e-3 && (p.broken - 0.5).abs() < 1e-3,
        "{p:?}"
    );
    // Twice at one point: the slope is zero there, and nothing is claimed.
    let (all, broken) = count("solve x in [-1, 2] : a * (x - 0.3) ^ 2 = 0");
    assert!(!all && broken == 0.0);
    // The unknown has a unit like everything else.
    let text = "input side : m in [1, 2]\n let area = side * side\n \
                solve x : m in [0, 3] : x * x = area";
    assert!(proof(text).everywhere());
    let wrong = "model m \"\" {\n input side : m in [1, 2]\n let a = side\n \
                 solve x : m in [0, 3] : x * x = a\n}\n";
    assert!(compile("t.ap", wrong).diagnostics.has_errors());
}

#[test]
fn it_is_a_question_about_real_numbers() {
    let m = model("input a in [1, 2]\n let b = a\n solve x in [0, 2] : x ^ 2 = a\n require b > 0");
    assert!(!applies(&m, 0, Reading::Computed) && applies(&m, 1, Reading::Computed));
    assert!(prove(&m, 0, Reading::Computed, Limits::default()).is_err());
    // The other rule is not disturbed by the loop that samples the equation.
    for reading in [Reading::Exact, Reading::Computed] {
        assert!(
            prove(&m, 1, reading, Limits::default())
                .unwrap()
                .everywhere()
        );
    }
    // And sampling it finds the solution too.
    let ran = interp::run(&m, &[1.7], ExecConfig::default());
    assert!(
        ran.rule_values.iter().any(|(_, v)| *v == 1.0),
        "{:?}",
        ran.rule_values
    );
}

#[test]
fn no_count_differs_from_the_roots_that_were_put_in() {
    // (x - r1)(x - r2)... times something without a root, plus a shift that is the input.
    let mut rng = Rng::seeded(9);
    let (mut known, mut parts) = (0, 0);
    for _ in 0..40 {
        let roots: Vec<f64> = (0..=rng.index(4))
            .map(|_| rng.index(13) as f64 / 2.0 - 3.0)
            .collect();
        let factors: Vec<String> = roots.iter().map(|r| format!("(x - {r:?})")).collect();
        let wanted = rng.index(4);
        let p = proof(&format!(
            "input shift in [-0.5, 0.5]\n let b = shift\n \
             solve x in [-4, 4] : {} * (x * x + 1) = shift has {wanted} solutions",
            factors.join(" * ")
        ));
        let f = |x: f64| roots.iter().map(|r| x - r).product::<f64>() * (x * x + 1.0);
        for part in &p.parts {
            let Some(verdict) = part.verdict else {
                continue;
            };
            parts += 1;
            let shift = part.sides[0].range.midpoint();
            // The changes of sign on a fine grid. Two solutions closer than that are possible only
            // near a shift where the number changes, and there nothing is decided.
            let steps = 10_000;
            let at = |i: u32| f(-4.0 + 8.0 * f64::from(i) / f64::from(steps)) - shift;
            let found = (0..steps)
                .filter(|i| (at(*i) < 0.0) != (at(i + 1) < 0.0))
                .count();
            assert_eq!(
                verdict,
                found == wanted,
                "{roots:?}, {shift}: {found} and not {wanted}"
            );
        }
        known += usize::from(p.undecided < 0.1);
    }
    assert!(known > 30 && parts > 60, "{known} {parts}");
}

#[test]
fn the_one_solution_has_a_name_and_the_interpreter_finds_its_value() {
    let m = model("input p in [1, 4]\n solve x in [0, 3] : x * x = p\n let root = x");
    for p in [1.0, 2.0, 2.25, 3.7, 4.0] {
        let found = interp::run(&m, &[p], ExecConfig::default()).outputs[0];
        assert!(
            (found - p.sqrt()).abs() <= 2.0 * f64::EPSILON * p.sqrt(),
            "{p}: {found}"
        );
    }
    // Without exactly one solution there is no value.
    let none = model("input p in [1, 4]\n solve x in [0, 1] : x * x = p + 1\n let root = x");
    assert!(interp::run(&none, &[2.0], ExecConfig::default()).outputs[0].is_nan());
}

#[test]
fn a_rule_about_the_solution_is_proven_for_every_input() {
    let square_root = "input p in [1, 4]\n solve x in [0, 3] : x * x = p\n ";
    for holds in [
        "x >= 0.9",
        "x < 2.1",
        "x * x <= p + 0.001",
        "x in [0.9, 2.1]",
    ] {
        let p = rule(&format!("{square_root}require {holds}"), 1);
        assert!(p.everywhere(), "{holds}: {} {}", p.holds, p.undecided);
    }
    let p = rule(&format!("{square_root}require x <= 1.5"), 1);
    assert!(p.broken > 0.5 && p.holds > 0.3, "{} {}", p.holds, p.broken);
    // Where it is not shown that there is one solution, nothing is said about it.
    let two = "input p in [1, 4]\n solve x in [-3, 3] : x * x = p\n require x <= 5";
    let p = rule(two, 1);
    assert!(
        p.holds == 0.0 && p.broken == 0.0,
        "{} {}",
        p.holds,
        p.broken
    );
}

#[test]
fn the_eccentric_anomaly_is_never_behind_the_mean_anomaly() {
    let p = rule(
        "input mean : rad in [0, 3.14159265]\n input e in [0, 0.99]\n \
         solve anomaly : rad in [0, 3.141592653589793] : anomaly - e * sin(anomaly) = mean\n \
         require anomaly >= mean",
        1,
    );
    assert!(p.everywhere(), "{} {}", p.holds, p.undecided);
}
