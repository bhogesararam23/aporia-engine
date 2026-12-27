//! `loop k in a..b`: what the number of a step comes to, by calculating and by proving.

use aporia_dsl::lower::compile;
use aporia_proof::{Limits, Reading, prove};

/// Is the rule of this model proven, in both readings?
fn proven(body: &str) -> bool {
    let compiled = compile("test.ap", &format!("model m \"\" {{\n{body}\n}}\n"));
    assert!(
        compiled.diagnostics.is_empty(),
        "{}\n{body}",
        compiled.diagnostics
    );
    [Reading::Exact, Reading::Computed]
        .into_iter()
        .all(|reading| {
            let limits = Limits {
                boxes: 200,
                steps: 100_000,
            };
            let proof = prove(&compiled.model, 0, reading, limits).unwrap();
            proof.everywhere()
        })
}

#[test]
fn a_loop_counts_from_its_first_number_to_its_last() {
    for (range, sum) in [
        ("1..4", 10),
        ("0..4", 10),
        ("3..5", 12),
        ("-2..1", -2),
        ("2..1", 0),
    ] {
        let body = format!(
            "state s = 0\nloop k in {range} {{\nadvance s = s + k\n}}\nlet y = s\nrequire {sum} <= y <= {sum}"
        );
        assert!(proven(&body), "{body}");
    }
}

#[test]
fn an_inner_loop_counts_again_each_time() {
    // The sum over i = 1..3 and j = 1..i of i * j is 1 + 6 + 18.
    assert!(proven(
        "state s = 0\nloop i in 1..3 {\nloop j in 1..i {\nadvance s = s + i * j\n}\n}\nlet y = s\n\
         require 25 <= y <= 25"
    ));
    // Both called k: the inner one is meant inside.
    assert!(proven(
        "state s = 0\nloop k in 1..3 {\nloop k in 1..2 {\nadvance s = s + k\n}\nadvance s = s + 10 * k\n}\n\
         let y = s\nrequire 69 <= y <= 69"
    ));
    // One after the other.
    assert!(proven(
        "state s = 0\nloop k in 1..3 {\nadvance s = s + k\n}\nloop k in 5..6 {\nadvance s = s + k\n}\n\
         let y = s\nrequire 17 <= y <= 17"
    ));
}

#[test]
fn the_sum_of_the_first_numbers_is_proven_for_every_n() {
    let body = "input n : count in [1, 1000000]\nstate s = 0\nloop k in 1..n {\nadvance s = s + k\n}\n\
                let y = s\nrequire 2 * y == n * (n + 1) within 1e-12";
    let compiled = compile("test.ap", &format!("model m \"\" {{\n{body}\n}}\n"));
    assert!(compiled.diagnostics.is_empty(), "{}", compiled.diagnostics);
    let limits = Limits {
        boxes: 200,
        steps: 100_000,
    };
    let proof = prove(&compiled.model, 0, Reading::Exact, limits).unwrap();
    assert!(proof.everywhere(), "{proof:?}");
}

#[test]
fn the_number_of_a_step_means_nothing_outside_its_loop() {
    for body in [
        "state s = 0\nloop k in 1..3 {\nadvance s = s + k\n}\nlet y = s + k",
        "state s = 0\nlet before = k\nloop k in 1..3 {\nadvance s = s + k\n}\nlet y = s",
        "state s = 0\nloop k in 1..3 {\nadvance k = s + k\n}\nlet y = s",
    ] {
        let compiled = compile("test.ap", &format!("model m \"\" {{\n{body}\n}}\n"));
        assert_eq!(
            compiled.diagnostics.error_count(),
            1,
            "{}",
            compiled.diagnostics
        );
    }
}
