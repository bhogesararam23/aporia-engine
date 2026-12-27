//! Differential equations: what is proven is about the equation, and not about a method for it.

use aporia_dsl::lower::compile;
use aporia_ir::Model;
use aporia_proof::{FLOW, Limits, Method, Proof, Reading, largest_rounding_error, prove};

fn model(text: &str) -> Model {
    let text = format!("model m \"\" {{\n{text}\n}}\n");
    let compiled = compile("test.ap", &text);
    let errors = &compiled.diagnostics;
    assert!(!errors.has_errors(), "{text}\n{errors}");
    compiled.model
}

fn proof(text: &str, reading: Reading) -> Proof {
    let limits = Limits {
        boxes: 600,
        ..Limits::default()
    };
    prove(&model(text), 0, reading, limits).expect("the domain is bounded")
}

#[test]
fn the_period_of_a_pendulum_at_a_right_angle() {
    let p = proof(
        "input time in [1.8, 1.9]\n state angle = 1.5707963267948966\n state speed = 0.0\n \
         flow time in 10 steps {\n angle' = speed\n speed' = -sin(angle)\n }\n let last = angle\n \
         require last > 0",
        Reading::Exact,
    );
    // A quarter of it is the complete elliptic integral K(sin 45 degrees).
    let quarter = 1.854_074_677_301_371_9;
    let bands = p.bands();
    let (before, after) = (bands.first().unwrap(), bands.last().unwrap());
    assert_eq!((before.1, after.1), (Some(true), Some(false)));
    assert!(before.0.hi <= quarter && quarter <= after.0.lo, "{bands:?}");
    assert!(after.0.lo - before.0.hi < 1e-6, "{bands:?}");
    assert!(p.methods.contains(&Method::Flow));
}

#[test]
fn a_rough_method_is_seen_only_in_the_other_reading() {
    // One step of Runge and Kutta for x' = -x over a time of 2 gives 1/3, and the solution is 0.135.
    let text = "input start in [1, 1.1]\n state x = start\n flow 2 in 1 steps {\n x' = -x\n }\n \
                let last = x\n require last < 0.2";
    assert!(proof(text, Reading::Exact).everywhere());
    let machine = proof(text, Reading::Computed);
    assert_eq!(machine.broken, 1.0);
    // The distance between the two is no rounding error, and no bound is given for one.
    assert_eq!(largest_rounding_error(&model(text), 0, 50), Ok(None));
}

#[test]
fn a_method_is_measured_against_the_equation() {
    // Euler's method with n steps misses 1/e by at most 1/(2n), and not by 1/(6n).
    let text = "input n : count in [1, 30]\n state euler = 1.0\n state exact = 1.0\n loop n {\n \
                advance euler = euler - euler / n\n }\n flow 1 in 10 steps {\n exact' = -exact\n }\n \
                let off = abs(euler - exact)\n require off <= 0.5 / n";
    assert!(proof(text, Reading::Exact).everywhere());
    let p = proof(&text.replace("0.5 / n", "0.16 / n"), Reading::Exact);
    assert_eq!(p.broken, 1.0);
}

#[test]
fn what_stays_the_same() {
    // The energy of an oscillator, and the angular momentum of a planet.
    let text = "input x0 in [0.9, 1]\n state x = x0\n state v = 0.0\n flow 6 in 20 steps {\n x' = v\n \
                v' = -x\n }\n let off = abs(x * x + v * v - x0 * x0)\n require off <= 1e-6";
    assert!(proof(text, Reading::Exact).everywhere());
    let orbit = "input speed in [0.999, 1]\n state x = 1.0\n state y = 0.0\n state u = 0.0\n \
                 state v = speed\n flow 2 in 20 steps {\n let r = hypot2\n x' = u\n y' = v\n \
                 u' = -x / r\n v' = -y / r\n }\n let off = abs(x * v - y * u - speed)\n \
                 require off <= 1e-4";
    let orbit = orbit.replace("hypot2", "(x * x + y * y) ^ 1.5");
    assert!(proof(&orbit, Reading::Exact).everywhere());
}

#[test]
fn one_flow_after_another_and_back() {
    let text = "input x0 in [0.5, 0.6]\n input t in [0.1, 1]\n state x = x0\n flow t in 10 steps {\n \
                x' = x * x\n }\n flow t in 10 steps {\n x' = -x * x\n }\n let off = abs(x - x0)\n \
                require off <= 0.02";
    let p = proof(text, Reading::Exact);
    assert!(p.everywhere(), "{} {:?}", p.holds, p.reasons);
}

#[test]
fn a_solution_that_ends_is_not_continued() {
    // x' = x^2 from 1 goes to infinity at time 1.
    let text = "input t in [0.5, 1.5]\n state x = 1.0\n flow t in 10 steps {\n x' = x * x\n }\n \
                let last = x\n require last >= 1";
    let p = proof(text, Reading::Exact);
    assert!(p.holds > 0.45 && p.holds <= 0.5, "{}", p.holds);
    assert_eq!(p.broken, 0.0);
    assert!(p.reasons.contains(FLOW));
    // Neither is one whose right side has no derivative there.
    let corner = "input x0 in [-1, 1]\n state x = x0\n flow 1 in 10 steps {\n x' = -abs(x)\n }\n \
                  let last = x\n require last <= 1";
    let p = proof(corner, Reading::Exact);
    assert!(!p.everywhere() && p.holds > 0.9);
}
