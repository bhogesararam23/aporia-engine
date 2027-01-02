//! A rule that holds for some inputs and not for others comes back with the condition under which it holds
//! (#247), and with nothing when no such condition can be shown.

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_proof::{By, hypothesis};

fn model(inputs: &str, body: &str) -> Model {
    let text = format!("model m \"\" {{\n {inputs}\n {body}\n}}\n");
    let compiled = compile("test.ap", &text);
    assert!(!compiled.diagnostics.has_errors(), "{text}");
    compiled.model
}

/// What the first rule holds exactly when.
fn when(inputs: &str, body: &str) -> Option<String> {
    hypothesis(&model(inputs, body), 0).map(|h| h.text)
}

fn said(inputs: &str, body: &str) -> String {
    when(inputs, body).unwrap_or_else(|| panic!("no condition for {body}"))
}

#[test]
fn a_rule_is_solved_for_its_input() {
    let stable = "let growth = abs(1 - 50 * step)\n require growth <= 1";
    assert_eq!(said("input step in [0, 0.08]", stable), "step <= 0.04");
    let line = "let price_margin = 100 - 4 * price\n require price_margin >= 0";
    assert_eq!(said("input price in [0, 50]", line), "price <= 25");
    let negative = "require 3 - 2 * x < 1";
    assert_eq!(said("input x in [0, 5]", negative), "x > 1");
}

#[test]
fn the_other_inputs_stand_in_the_condition() {
    let routh = "let margin = a * 4 - gain\n require margin > 0";
    let inputs = "input a in [0, 1]\n input gain in [0, 4]";
    assert_eq!(said(inputs, routh), "gain < a * 4");
    let roots = "require b * b - 4 * c >= 0";
    let inputs = "input b in [-2, 2]\n input c in [0, 1]";
    assert_eq!(said(inputs, roots), "c <= b^2 / 4");
    let queue = "require a * b < 1";
    let inputs = "input a in [0.5, 2]\n input b in [0, 2]";
    assert_eq!(said(inputs, queue), "b < 1 / a");
}

#[test]
fn functions_are_taken_back() {
    let decay = "require exp(-x) >= 0.5";
    let h = hypothesis(&model("input x in [0, 3]", decay), 0).expect("solved");
    assert_eq!(h.by, By::Solving);
    assert!(h.text.starts_with("x <= "), "{}", h.text);
    assert!(h.text.contains("0.693147"), "{}", h.text);
    let flow = "require 1000 * speed / 2 <= 2300";
    assert_eq!(said("input speed in [0, 10]", flow), "speed <= 4.6");
    let root = "require sqrt(9.80665 * depth) >= 7";
    let text = said("input depth in [1, 100]", root);
    assert!(
        text.starts_with("depth >= ") && text.contains("4.99660"),
        "{text}"
    );
}

#[test]
fn an_input_that_occurs_twice() {
    // Bayes: above and below a fraction, affine once the positive denominator is multiplied out.
    let bayes = "let hit = 0.99 * p\n let false_hit = 0.05 * (1 - p)\n let ill = hit / (hit + false_hit)\n require ill >= 0.5";
    let text = said("input p in [0, 0.2]", bayes);
    assert!(
        text.starts_with("p >= ") && text.contains("0.048076"),
        "{text}"
    );
    // Hill: everything goes through one part, and that is solved first.
    let hill =
        "let part = (pressure / 26.8)^2.7\n let filled = part / (1 + part)\n require filled >= 0.9";
    let text = said("input pressure in [10, 110]", hill);
    assert!(
        text.starts_with("pressure >= ") && text.contains("60.47"),
        "{text}"
    );
    // A factor whose sign is known is dropped.
    let wave = "require -2 * c * (1 - c) * (1 - cos(angle)) <= 0";
    let inputs = "input c in [0.01, 1.5]\n input angle in [0.1, 3.14]";
    assert_eq!(said(inputs, wave), "c <= 1");
}

#[test]
fn whole_numbers_are_decided_one_by_one() {
    let gap = "require n * n - 7 * n + 10 > 0";
    let h = hypothesis(&model("input n : count in [0, 10]", gap), 0).expect("decided");
    assert_eq!(
        (h.by, h.text.as_str()),
        (By::EveryValue, "n <= 1 or n >= 6")
    );
    let solids = "require 2 * (p + q) - p * q > 0";
    let inputs = "input p : count in [3, 8]\n input q : count in [3, 8]";
    assert_eq!(
        said(inputs, solids),
        "(p, q) is one of (3, 3), (3, 4), (3, 5), (4, 3), (5, 3)"
    );
}

#[test]
fn nothing_is_said_when_it_cannot_be_shown() {
    // The input occurs twice and neither can be taken back.
    assert_eq!(
        when("input x in [0, 3]", "require sin(x) + x * x <= 2"),
        None
    );
    // The sign of neither factor is known.
    let inputs = "input x in [-1, 1]\n input y in [0, 2]";
    assert_eq!(when(inputs, "require x * (y - 1) <= 0.25"), None);
    // It holds everywhere, or nowhere: there is no border to describe.
    assert_eq!(when("input x in [0, 1]", "require x >= 0"), None);
    assert_eq!(when("input x in [0, 1]", "require x > 2"), None);
}

#[test]
fn it_is_written_as_a_person_would() {
    // The shorter of the two lists.
    let near = "require abs(step - 5) * abs(step - 7) == 0 or abs(step - 5) * abs(step - 7) < 0";
    let near = near.replace("== 0", "<= 0");
    assert_eq!(
        said("input step : count in [1, 20]", &near),
        "step is one of 5, 7"
    );
    // Logarithms of powers of ten, and no `ln(1)`.
    let quakes = "require 10^(8 - m) <= 1";
    assert_eq!(said("input m in [4, 10]", quakes), "m >= 8");
    let moment = "require 10 ^ (1.5 * (m - 4)) >= 1000";
    assert_eq!(said("input m in [5, 9]", moment), "m >= 6");
    let disc = "require pi * r^2 <= 2";
    let text = said("input r in [0, 2]", disc);
    assert!(text.starts_with("r <= sqrt(2 / pi)"), "{text}");
}

#[test]
fn a_square_of_either_sign() {
    let both = "require x ^ 2 <= 2";
    assert_eq!(
        said("input x in [-2, 2]", both),
        "x <= sqrt(2) (about 1.41421356) and x >= -sqrt(2) (about -1.41421356)"
    );
}

#[test]
fn an_odd_power_rises_everywhere() {
    let roots = "require -4 * p ^ 3 - 27 * q ^ 2 >= 0";
    let text = said("input p in [-3, 0]\n input q in [-2, 2]", roots);
    assert!(text.starts_with("p <= cbrt("), "{text}");
}

#[test]
fn a_whole_number_input_can_be_solved_for_too() {
    let hamming = "require 2 ^ c - (d + c + 1) >= 0";
    let inputs = "input d : count in [1, 40]\n input c : count in [1, 8]";
    assert_eq!(said(inputs, hamming), "d <= 2^c - 1 - c");
}

#[test]
fn a_quadratic_is_solved_by_its_formula() {
    let stop = "require v * 1 + v^2 / (2 * 0.7 * 9.80665) <= 50";
    let text = said("input v in [1, 40]", stop);
    assert_eq!(
        text,
        "v <= (-1 + sqrt(1 + 200 / (2 * 0.7 * 9.80665))) * (2 * 0.7 * 9.80665) / 2 (about 20.2201929)"
    );
    // Between the two roots.
    let between = "require x^2 - 3 * x + 2 <= 0";
    assert_eq!(said("input x in [-5, 5]", between), "x <= 2 and x >= 1");
}

#[test]
fn over_a_shared_denominator() {
    let dilemma = "require 3 / (1 - d) >= 5 + d * 1 / (1 - d)";
    assert_eq!(said("input d in [0, 0.99]", dilemma), "d >= 0.5");
    let logistic = "require r * (1 - 2 * (1 - 1 / r)) >= -1";
    assert_eq!(said("input r in [1, 4]", logistic), "r <= 3");
}

#[test]
fn nothing_is_left_that_undoes_itself() {
    // No constant term: the roots are zero and one fraction, and no square root is taken of a square.
    let inputs = "input x in [-10, 10]\n input y in [1, 2]\n input z in [1, 2]";
    assert_eq!(
        said(inputs, "require y * x^2 - z * x <= 0"),
        "x <= z / y and x >= 0"
    );
    // No `* (-1)`.
    let bayes = "let hit = 0.99 * p\n let false_hit = 0.05 * (1 - p)\n require hit / (hit + false_hit) >= 0.5";
    let text = said("input p in [0, 0.2]", bayes);
    assert!(
        text.contains("(0.99 - 0.05)") && !text.contains("(-1)"),
        "{text}"
    );
}

fn atoms(inputs: &str, body: &str) -> Option<Vec<String>> {
    let found = hypothesis(&model(inputs, body), 0).expect(body);
    found.linear
}

#[test]
fn what_linear_arithmetic_can_check_is_said_to_be_so() {
    let euler = "require abs(1 - 50 * step) <= 1";
    assert_eq!(
        atoms("input step in [0, 0.08]", euler),
        Some(vec!["step ≤ 0.04".to_string()])
    );
    let routh = "require a * 4 - gain > 0";
    assert_eq!(
        atoms("input a in [0, 1]\n input gain in [0, 4]", routh),
        Some(vec!["gain < a * 4".to_string()])
    );
    // A product of inputs, a square and a logarithm are beyond it.
    assert_eq!(
        atoms(
            "input a in [0.5, 2]\n input b in [0, 2]",
            "require a * b < 1"
        ),
        None
    );
    assert_eq!(atoms("input x in [-2, 2]", "require x ^ 2 <= 2"), None);
    assert_eq!(atoms("input x in [0, 3]", "require exp(-x) >= 0.5"), None);
    // One claim or another, and the size of a number from above, turn into cases.
    assert_eq!(atoms("input x in [-3, 3]", "require abs(x) >= 1"), None);
    assert_eq!(atoms("input x in [0, 3]", "require x <= 1 or x >= 2"), None);
}

#[test]
fn factors_that_cancel_are_taken_together() {
    let inputs = "input speed in [0, 10]\n input gap in [0, 5]";
    let rule = "let half = (speed - 1) / 2\n require half <= gap * 0.5";
    assert_eq!(said(inputs, rule), "speed <= gap + 1");
}

#[test]
fn a_mathematical_constant_is_not_for_linear_arithmetic() {
    // Lean keeps `sqrt2` as the root it is, and linear arithmetic cannot take it for a number.
    assert_eq!(atoms("input x in [0, 3]", "require x * sqrt2 <= 2"), None);
}

#[test]
fn values_listed_out_of_order_are_put_in_order() {
    // Taken as they are written, 5 holds, 1 does not and 3 does, which read as `v <= 5 or v >= 3`.
    assert_eq!(said("input v in {5, 1, 3}", "require v >= 3"), "v >= 3");
    assert_eq!(said("input v in {9, 2, 7, 4}", "require v <= 4"), "v <= 4");
}

#[test]
fn an_input_that_the_rule_does_not_use_is_left_out() {
    let inputs = "input a : count in [1, 4]\n input b : count in [1, 4]";
    assert_eq!(said(inputs, "require a >= 3"), "a >= 3");
    assert_eq!(said(inputs, "assume b >= 2\n require a >= 3"), "a >= 3");
}
