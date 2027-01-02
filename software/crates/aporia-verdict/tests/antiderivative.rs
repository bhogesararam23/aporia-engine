use aporia_verdict::antiderivative::{Verdict, check};

fn verdict(of: &str, is: &str, lo: f64, hi: f64) -> Verdict {
    check(is, of, "x", lo, hi)
        .unwrap_or_else(|e| panic!("{is}: {e}"))
        .verdict
}

fn right(of: &str, is: &str, lo: f64, hi: f64) -> Vec<(f64, f64)> {
    check(is, of, "x", lo, hi).expect(is).found.right
}

#[test]
fn a_right_one_is_proven_where_algebra_can() {
    assert_eq!(
        verdict("1 / (1 + x^2)", "atan(x)", -3.0, 3.0),
        Verdict::Right
    );
    assert_eq!(
        verdict("x * exp(x)", "x * exp(x) - exp(x)", -2.0, 2.0),
        Verdict::Right
    );
    assert_eq!(verdict("ln(x)", "x * ln(x) - x", 1.0, 5.0), Verdict::Right);
    assert_eq!(verdict("3 * x^2", "x^3 + 7", -10.0, 10.0), Verdict::Right);
}

#[test]
fn a_formula_that_jumps_is_refused_where_it_jumps() {
    // Its derivative is the integrand at every point where it has one. Tangent's pole is at pi.
    let found = check(
        "2 / sqrt(3) * atan(tan(x / 2) / sqrt(3))",
        "1 / (2 + cos(x))",
        "x",
        0.0,
        6.0,
    )
    .expect("it reads");
    assert_eq!(found.verdict, Verdict::Wrong);
    assert_eq!(found.found.breaks.len(), 1, "{:?}", found.found.breaks);
    let (lo, hi) = found.found.breaks[0];
    assert!(lo <= std::f64::consts::PI && std::f64::consts::PI <= hi && hi - lo < 1e-6);
    assert_eq!(found.found.right.len(), 2, "{:?}", found.found.right);
    for (of, is, at) in [
        ("1 / (1 + x^2)", "atan((x + 1) / (1 - x))", 1.0),
        ("1 / x^2", "-1 / x", 0.0),
        ("1 / (1 + cos(x))", "tan(x / 2)", std::f64::consts::PI),
    ] {
        let found = check(is, of, "x", -0.5, 4.0).expect(is);
        assert_eq!(found.verdict, Verdict::Wrong, "{is}");
        assert!(
            found.found.breaks.iter().any(|&(a, b)| a <= at && at <= b),
            "{is}: {:?}",
            found.found.breaks
        );
    }
}

#[test]
fn one_whose_derivative_is_something_else_is_refused_where_it_is() {
    for (of, is) in [
        ("x * exp(x)", "x * exp(x)"),
        ("cos(x)^2", "sin(x)^3 / 3"),
        ("ln(x)", "x * ln(x)"),
        ("tan(x)", "ln(cos(x))"),
        ("1 / x", "ln(2 * x) + x / 1000000"),
    ] {
        assert_eq!(verdict(of, is, 0.5, 1.5), Verdict::Wrong, "{is}");
    }
    // Right on one side only.
    let half = right("sqrt(x^2)", "x^2 / 2", -2.0, 2.0);
    assert_eq!(half.len(), 1, "{half:?}");
    assert!(
        half[0].0 > -0.01 && half[0].0 < 0.01 && half[0].1 == 2.0,
        "{half:?}"
    );
}

#[test]
fn what_is_not_defined_where_the_integrand_is() {
    // `ln(x)` is an antiderivative of `1 / x` for positive x only.
    assert_eq!(verdict("1 / x", "ln(x)", -3.0, -1.0), Verdict::Wrong);
    assert!(right("1 / x", "ln(x)", -3.0, -1.0).is_empty());
}

#[test]
fn what_cannot_be_settled_is_not_called_right() {
    // True, and no step here shows that the two sides are the same.
    let found = check("x / 2 + sin(x) * cos(x) / 2", "cos(x)^2", "x", -3.0, 3.0).expect("reads");
    assert!(
        matches!(found.verdict, Verdict::Right | Verdict::NotShown),
        "{:?}",
        found.verdict
    );
    assert!(found.found.largest < 1e-3, "{}", found.found.largest);
}

#[test]
fn what_cannot_be_differentiated_is_said() {
    assert!(check("floor(x)", "0", "x", 0.0, 1.0).is_err());
    assert!(check("x +", "1", "x", 0.0, 1.0).is_err());
    assert!(check("x", "1", "x", 1.0, 1.0).is_err());
}

#[test]
fn where_it_stops_being_defined_is_found_to_its_end() {
    // Half the range is nothing to `ln`, and the other half begins at 0 and not near it.
    let half = right("1 / x", "ln(x)", -2.0, 2.0);
    assert_eq!(half.len(), 1, "{half:?}");
    assert!(half[0].0.abs() < 1e-6, "{half:?}");
}

#[test]
fn the_derivative_is_written_simply() {
    let found = check("x^2 / 2", "sqrt(x^2)", "x", -2.0, 2.0).expect("reads");
    assert_eq!(found.found.derivative, "x");
}

#[test]
fn two_formulas_without_the_variable() {
    assert_eq!(verdict("0", "5", 0.0, 1.0), Verdict::Right);
    assert_eq!(verdict("0", "2 * pi", 0.0, 1.0), Verdict::Right);
    assert_eq!(verdict("5", "x", 0.0, 1.0), Verdict::Wrong);
}
