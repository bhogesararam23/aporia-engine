//! Rules about a loop that are proven for every number of rounds.

use aporia_dsl::lower::compile;
use aporia_proof::{Limits, Proof, Reading, prove};

fn proof(text: &str) -> Proof {
    let text = format!("model m \"\" {{\n{text}\n}}\n");
    let compiled = compile("test.ap", &text);
    assert!(!compiled.diagnostics.has_errors(), "{text}");
    prove(&compiled.model, 0, Reading::Exact, Limits::default()).expect("the domain is bounded")
}

fn sum(term: &str, rule: &str) -> Proof {
    proof(&format!(
        "input n : count in [1, 40]\n state k = 0.0\n state sum = 0.0\n loop n {{\n \
         advance k = k + 1\n advance sum = sum + {term}\n }}\n {rule}"
    ))
}

#[test]
fn sums_with_a_closed_form() {
    let gauss = "let off = abs(sum - n * (n + 1) / 2)\n require off <= 0";
    let p = sum("k", gauss);
    assert!(p.everywhere());
    assert_eq!(
        p.induction.as_ref().map(|i| (i.input, i.from)),
        Some((0, 1.0))
    );
    // Nicomachus: the cubes add up to the square of what the numbers add up to.
    let cubes = "let off = abs(sum - (n * (n + 1) / 2) ^ 2)\n require off <= 0";
    assert!(sum("k ^ 3", cubes).induction.is_some());
    let off_by_one = "let off = abs(sum - n * (n + 1) / 2 - 1)\n require off <= 0";
    let p = sum("k", off_by_one);
    assert!(p.induction.is_none());
    assert_eq!(p.broken, 1.0);
}

#[test]
fn what_is_true_in_the_domain_and_not_beyond_it_is_not_proven_by_induction() {
    // n(n + 1)/2 <= 100 n holds up to n = 199.
    let p = sum("k", "require sum <= 100 * n");
    assert!(p.everywhere(), "it does hold up to 40");
    assert!(p.induction.is_none());
    // At n = 0 the sum is zero, and it is positive only from 1 on.
    let from_zero = "input n : count in [0, 40]\n state k = 0.0\n state sum = 0.0\n loop n {\n \
                     advance k = k + 1\n advance sum = sum + k\n }\n require sum > 0";
    let p = proof(from_zero);
    assert!(p.induction.is_none() && p.broken > 0.0);
    assert!(
        proof(&from_zero.replace("[0, 40]", "[1, 40]"))
            .induction
            .is_some()
    );
    // (n - 41)(n - 42) is never negative for whole n, and there is no telling from the formula alone.
    let p = sum("1", "let v = (sum - 41) * (sum - 42)\n require v > 0");
    assert!(p.everywhere() && p.induction.is_none());
}

#[test]
fn a_rule_that_carries_itself() {
    // Bernoulli's inequality, for every x and every n.
    let power = "input x in [-1, 5]\n input n : count in [1, 9]\n state p = 1.0\n loop n {\n \
                 advance p = p * (1 + x)\n }";
    let p = proof(&format!("{power}\n require p >= 1 + n * x"));
    assert!(p.everywhere() && p.induction.is_some());
    // With x below -1 a factor is negative, and the step does not follow.
    let wider = power.replace("[-1, 5]", "[-3, 5]");
    let p = proof(&format!("{wider}\n require p >= 1 + n * x"));
    assert!(p.induction.is_none());
    let p = proof(&format!("{power}\n require p >= 1 + 1.01 * n * x"));
    assert!(p.induction.is_none() && !p.everywhere());
    // It starts to hold later than the domain does.
    let doubled = "input n : count in [1, 30]\n state p = 1.0\n loop n {\n advance p = 2 * p\n }";
    assert!(
        proof(&format!("{doubled}\n require p >= 2 * n"))
            .induction
            .is_some()
    );
    let squares = proof(&format!("{doubled}\n require p >= n ^ 2"));
    assert!(
        squares.induction.is_none() && squares.broken > 0.0,
        "2^3 < 3^2"
    );
}

#[test]
fn identities_that_carry_themselves() {
    // Cassini's identity for the Fibonacci numbers.
    let fibonacci = "input n : count in [0, 30]\n state a = 0.0\n state b = 1.0\n state c = 0.0\n \
                     state sign = 1.0\n loop n {\n advance c = a + b\n advance a = b\n \
                     advance b = c\n advance sign = -sign\n }";
    let cassini = "let off = abs(b ^ 2 - b * a - a ^ 2 - sign)\n require off <= 0";
    let p = proof(&format!("{fibonacci}\n {cassini}"));
    assert!(p.everywhere() && p.induction.is_some());
    let wrong = "let off = abs(b ^ 2 - b * a - a ^ 2 - 1)\n require off <= 0";
    assert!(proof(&format!("{fibonacci}\n {wrong}")).induction.is_none());
    // The geometric series.
    let series = "input r in [0, 0.9]\n input n : count in [0, 30]\n state p = 1.0\n \
                  state sum = 0.0\n loop n {\n advance sum = sum + p\n advance p = p * r\n }\n \
                  let off = abs(sum * (1 - r) - 1 + p)\n require off <= 0";
    assert!(proof(series).induction.is_some());
    // A tolerance does not hide that both sides are equal, and one that is needed is not overlooked.
    let near = series.replace("off <= 0", "off <= 1e-12");
    assert!(proof(&near).induction.is_some());
    let starts_wrong = near.replace("sum = 0.0", "sum = 1e-13");
    assert!(proof(&starts_wrong).induction.is_none());
}

#[test]
fn a_loop_that_hangs_on_its_own_length_is_another_loop_for_every_n() {
    // The step is 1/n, so n + 1 rounds do not begin with n rounds.
    let text = "input n : count in [1, 30]\n let h = 1 / n\n state x = 0.0\n loop n {\n \
                advance x = x + h\n }\n let off = abs(x - 1)\n require off <= 0";
    let p = proof(text);
    assert!(p.induction.is_none() && p.everywhere());
}

#[test]
fn no_claim_about_all_numbers_is_wrong_for_the_first_two_hundred() {
    let mut seed = 5u64;
    let mut next = |below: u64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % below
    };
    let mut claimed = 0;
    for _ in 0..300 {
        // s goes to a s + b k + c, and the rule is s >= d n + e.
        let [a, b, c] = [next(4), next(5), next(7)].map(|v| v as f64 - 1.0);
        let [d, e, start] = [next(7), next(5), next(3)].map(|v| v as f64 - 2.0);
        let text = format!(
            "input n : count in [1, 6]\n state k = 0.0\n state s = {start:?}\n loop n {{\n \
             advance s = {a:?} * s + {b:?} * k + {c:?}\n advance k = k + 1\n }}\n \
             require s >= {d:?} * n + {e:?}"
        );
        let p = proof(&text);
        if p.induction.is_none() {
            continue;
        }
        claimed += 1;
        let (mut s, mut k) = (start, 0.0);
        for n in 1..200 {
            s = a * s + b * k + c;
            k += 1.0;
            assert!(s >= d * f64::from(n) + e, "n = {n}: {text}");
        }
    }
    assert!(
        claimed > 60,
        "only {claimed} were claimed, so little was tested"
    );
}
