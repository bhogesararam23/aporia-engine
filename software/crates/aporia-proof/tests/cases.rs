//! `if c then a else b`: only the side that is taken counts, and a proof cuts where the side changes.

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_proof::{Limits, Proof, Reading, prove};

fn model(body: &str) -> Model {
    let compiled = compile("test.ap", &format!("model m \"\" {{\n{body}\n}}\n"));
    assert!(
        compiled.diagnostics.is_empty(),
        "{}\n{body}",
        compiled.diagnostics
    );
    compiled.model
}

fn proof(body: &str, reading: Reading) -> Proof {
    prove(&model(body), 0, reading, Limits::default()).expect("the domain is bounded")
}

fn proven(body: &str) {
    for reading in [Reading::Exact, Reading::Computed] {
        let proof = proof(body, reading);
        assert!(proof.everywhere(), "{reading:?} {body}: {proof:?}");
    }
}

#[test]
fn the_absolute_value_written_out() {
    proven("input x in [-1, 1]\nlet y = if x > 0 then x else -x\nrequire y >= 0");
    proven("input x in [-1, 1]\nlet y = if x > 0 then x else -x\nrequire y <= 1");
}

#[test]
fn a_side_that_is_not_taken_does_not_have_to_exist() {
    proven("input x in [-1, 2]\nlet y = if x > 0 then sqrt(x) else 0\nrequire y <= 1.5");
    // The border is at a number that halving never hits.
    proven("input x in [0, 2]\nlet y = if x >= 0.3 then sqrt(x - 0.3) else 0\nrequire y <= 1.5");
    proven("input x in [0, 2]\nlet y = if 0.3 < x then 0.3 / x else 1\nrequire 0 <= y");
    proven(
        "input n : count in [0, 9]\nlet y = if n >= 3 then 1 / (n - 2) else 1.0\nrequire y <= 1",
    );
}

#[test]
fn a_jump_is_no_obstacle() {
    // A tax of 20% that becomes 40% above 50,000, on the part above it, and one on everything.
    proven(
        "input income in [0, 200000]\nconst step = 50000.0\n\
         let tax = if income <= step then 0.2 * income else 0.2 * step + 0.4 * (income - step)\n\
         require tax <= 0.4 * income",
    );
    let body = "input income in [0, 200000]\nlet tax = if income <= 50000 then 0.2 * income else 0.4 * income\n\
                let rest = income - tax\nrequire rest <= 110000";
    let p = proof(body, Reading::Exact);
    assert!(p.broken > 0.0 && p.holds > 0.9, "{p:?}");
}

#[test]
fn conditions_can_be_joined_and_cases_put_into_each_other() {
    proven(
        "input x in [-3, 3]\nlet y = if x > -1 and x < 1 then x^2 else if x >= 1 then 1.0 else 1\n\
         require 0 <= y <= 1",
    );
    proven("input x in [-3, 3]\nlet y = if not (x > 0) then 0 else x\nrequire y >= 0");
}

#[test]
fn a_loop_may_have_cases_too() {
    // Collatz from 6: 3, 10, 5, 16, 8, 4, 2, 1.
    proven(
        "state n = 6.0\nloop 8 {\nadvance n = if n % 2 == 0 then round(n / 2) else 3 * n + 1\n}\nlet y = n\n\
         require 1 <= y <= 1",
    );
}

/// What the proof says about a number is what the interpreters calculate for it.
#[test]
fn the_interpreters_agree() {
    let m = model(
        "input x in [-2, 2]\nlet y = if x > 0.5 then ln(x - 0.5) else if x < -1 then x^2 else 1 / (2 - x)",
    );
    for i in 0..=400 {
        let x = f64::from(i) / 100.0 - 2.0;
        let expected = if x > 0.5 {
            (x - 0.5).ln()
        } else if x < -1.0 {
            x * x
        } else {
            1.0 / (2.0 - x)
        };
        let found = aporia_runtime::run(&m, &[x], aporia_runtime::ExecConfig::default());
        assert_eq!(found.outputs[0].to_bits(), expected.to_bits(), "{x}");
        assert!(found.flags.is_clean(), "{x}: {:?}", found.flags);
    }
}
