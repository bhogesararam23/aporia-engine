//! Results that are known, proven here for every input.

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_proof::{Limits, PASSES, Proof, Reading, hopeless, prove};

fn model(text: &str) -> Model {
    let compiled = compile("test.ap", text);
    assert!(!compiled.diagnostics.has_errors(), "{text}");
    compiled.model
}

fn proof(text: &str, reading: Reading) -> Proof {
    let limits = Limits {
        boxes: 3000,
        ..Limits::default()
    };
    prove(&model(text), 0, reading, limits).expect("the domain is bounded")
}

const DECAY: &str = "model d \"\" {\n input dt in [0.001, 0.6]\n state e = 1.0\n loop 41 {\n \
                     advance e = e - 2 * e * dt\n }\n let last = e\n require last > 0\n}\n";

#[test]
fn explicit_euler_on_a_decay_changes_sign_at_the_step_the_theory_gives() {
    // e_41 = (1 - 2 dt)^41, positive exactly for dt < 1/2.
    let p = proof(DECAY, Reading::Exact);
    let bands = p.bands();
    assert_eq!(bands.first().unwrap().1, Some(true));
    assert_eq!(bands.last().unwrap().1, Some(false));
    let (good, bad) = (bands.first().unwrap().0, bands.last().unwrap().0);
    assert!(good.hi <= 0.5 && good.hi > 0.499_999, "{good:?}");
    assert!(bad.lo >= 0.5 && bad.lo < 0.500_001, "{bad:?}");
}

#[test]
fn the_two_readings_part_where_a_number_gets_too_large() {
    let text = "model x \"\" {\n input x in [0, 1000]\n let y = exp(x)\n require finite(y)\n}\n";
    let exact = proof(text, Reading::Exact);
    assert!(exact.everywhere() && !exact.assumed_library);
    let computed = proof(text, Reading::Computed);
    assert!(computed.assumed_library, "exp is a library function");
    let bands = computed.bands();
    assert_eq!(bands.first().unwrap().1, Some(true));
    assert_eq!(bands.last().unwrap().1, Some(false));
    assert!(
        (bands.last().unwrap().0.lo - 709.79).abs() < 0.1,
        "{bands:?}"
    );
}

#[test]
fn a_rule_that_touches_its_bound_is_proven() {
    // The inequality of the arithmetic and the geometric mean, with equality along x = y.
    let text = "model m \"\" {\n input x in [1, 2]\n input y in [1, 2]\n \
                let d = (x - y) * (x - y)\n require d >= 0\n}\n";
    assert!(proof(text, Reading::Exact).everywhere());
    assert!(proof(text, Reading::Computed).everywhere());
}

#[test]
fn an_infinity_times_zero_is_no_number_and_is_not_overlooked() {
    let text = "model m \"\" {\n input x in [1, 2]\n input y in [0, 1]\n \
                let z = exp(800 * x) * y\n require z >= 0\n}\n";
    let p = proof(text, Reading::Computed);
    assert!(!p.everywhere(), "at y = 0 the machine calculates NaN");
    assert!(proof(text, Reading::Exact).everywhere());
}

#[test]
fn whole_numbers_and_choices_are_counted() {
    let text = "model m \"\" {\n input n : count in [1, 5]\n input k in {1, 2}\n \
                let z = n * k\n require z <= 4\n}\n";
    // (1, 1) to (4, 1) and (1, 2), (2, 2): six of ten.
    let p = proof(text, Reading::Exact);
    assert!((p.holds - 0.6).abs() < 1e-12, "{}", p.holds);
    assert!((p.broken - 0.4).abs() < 1e-12, "{}", p.broken);
    assert_eq!(p.undecided, 0.0);
}

#[test]
fn a_loop_whose_length_is_an_input_is_followed_once_it_is_known() {
    let text = "model m \"\" {\n input n : count in [0, 20]\n state s = 0.0\n loop n {\n \
                advance s = s + 0.5\n }\n let z = s\n require z <= 5\n}\n";
    let p = proof(text, Reading::Computed);
    assert_eq!(p.undecided, 0.0);
    assert!((p.holds - 11.0 / 21.0).abs() < 1e-12, "{}", p.holds);
    // With no work allowed, nothing is claimed and the reason is given.
    let none = Limits {
        boxes: 0,
        ..Limits::default()
    };
    let p = prove(&model(text), 0, Reading::Computed, none).unwrap();
    assert_eq!((p.holds, p.broken), (0.0, 0.0));
    assert!(p.reasons.contains(PASSES) && !hopeless(PASSES));
}

#[test]
fn a_value_without_a_real_result_breaks_the_rule_and_is_not_undecided() {
    let text = "model m \"\" {\n input v in [-5, 20]\n let l = ln(v)\n require finite(l)\n}\n";
    let p = proof(text, Reading::Exact);
    assert!((p.broken - 0.2).abs() < 1e-6, "{}", p.broken);
    assert!((p.holds - 0.8).abs() < 1e-6, "{}", p.holds);
    assert!(p.largest_broken().unwrap().sides[0].range.hi <= 0.0);
}

#[test]
fn the_same_proof_comes_out_twice() {
    let a = proof(DECAY, Reading::Exact);
    let b = proof(DECAY, Reading::Exact);
    assert_eq!(a.parts, b.parts);
}

#[test]
fn a_rule_that_does_not_exist_is_an_error() {
    let m = model(DECAY);
    assert!(prove(&m, 5, Reading::Exact, Limits::default()).is_err());
}

#[test]
fn terms_that_cancel_do_cancel() {
    // The energy of a damped oscillator: x and v meet with both signs.
    let text = "model m \"\" {\n input x in [-1, 1]\n input v in [-1, 1]\n \
                let power = v * (-x - 0.3 * v) + x * v\n require power <= 0\n}\n";
    assert!(proof(text, Reading::Exact).everywhere());
    // (x + 1) - x is 1 for every number, and for the machine only up to 2^53.
    let text = "model m \"\" {\n input n : count in [50, 55]\n state x = 1.0\n loop n {\n \
                advance x = x + x\n }\n let step = (x + 1) - x\n require step >= 1\n}\n";
    assert!(proof(text, Reading::Exact).everywhere());
    let computed = proof(text, Reading::Computed);
    assert!((computed.holds - 0.5).abs() < 1e-12, "{}", computed.holds);
    assert_eq!(computed.undecided, 0.0);
}

#[test]
fn remainders_are_followed() {
    // Fermat's little theorem for the primes up to 13.
    let text = "model m \"\" {\n input p : count in {2, 3, 5, 7, 11, 13}\n input a : count in [0, 12]\n \
                state r = 1.0\n loop p {\n advance r = r * a % p\n }\n let off = abs(r - a % p)\n \
                require off <= 0\n}\n";
    for reading in [Reading::Exact, Reading::Computed] {
        assert!(proof(text, reading).everywhere());
    }
    let text = "model m \"\" {\n input x in [-3, 3]\n let r = x % 2\n require r < 1\n}\n";
    let p = proof(text, Reading::Exact);
    // [-2, -1), [0, 1) and [2, 3).
    assert!((p.holds - 0.5).abs() < 1e-5 && p.undecided < 1e-5, "{p:?}");
}

#[test]
fn infinity_over_infinity_is_certainly_no_number() {
    let text = "model m \"\" {\n input x in [0, 1000]\n let e = exp(x)\n let s = e / (e + 1)\n \
                require finite(s)\n}\n";
    assert!(proof(text, Reading::Exact).everywhere());
    let computed = proof(text, Reading::Computed);
    assert!(
        (computed.broken - 0.2902).abs() < 1e-3,
        "{}",
        computed.broken
    );
}
