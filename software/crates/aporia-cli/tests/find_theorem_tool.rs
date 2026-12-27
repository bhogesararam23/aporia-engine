//! `find_theorem` with the real Mathlib: twenty things that are known, ten by their statement and ten by words.
//!
//! `APORIA_LEAN_PROJECT` names a Lean project whose packages are fetched, as `software/lean` is in the job of
//! `.github/workflows/lean.yml`. Without it there is nothing to look in and the test says so.
#![cfg(unix)]

mod common;
mod scripted;
use scripted::investigate;
use std::path::PathBuf;

/// A statement and the theorem in Mathlib that it is.
const STATEMENTS: [(&str, &str); 10] = [
    ("∀ a b : ℝ, a * b = b * a", "mul_comm"),
    ("∀ x : ℝ, x + 1 ≤ Real.exp x", "add_one_le_exp"),
    ("∀ x : ℝ, Real.sin x ≤ 1", "sin_le_one"),
    ("∀ p : ℕ, p.Prime → 2 ≤ p", "two_le"),
    ("∀ a b : ℝ, |a + b| ≤ |a| + |b|", "abs_add"),
    ("∀ x : ℝ, 0 ≤ Real.sqrt x", "sqrt_nonneg"),
    ("∀ n : ℕ, n < 2 ^ n", "lt_two_pow"),
    (
        "∀ x : ℝ, Real.sin x ^ 2 + Real.cos x ^ 2 = 1",
        "sin_sq_add_cos_sq",
    ),
    ("∀ a b : ℕ, a.gcd b = b.gcd a", "gcd_comm"),
    ("∀ x : ℝ, 0 < x → Real.log x ≤ x - 1", "log_le_sub_one"),
];

/// Words and a theorem that has them.
const WORDS: [(&[&str], &str); 10] = [
    (
        &["intermediate", "value", "icc"],
        "- intermediate_value_Icc",
    ),
    (&["exists", "infinite", "primes"], "exists_infinite_primes"),
    (
        &["exists", "deriv", "eq", "slope"],
        "- exists_deriv_eq_slope",
    ),
    (&["irrational", "sqrt", "two"], "irrational_sqrt_two"),
    (
        &["zmod", "pow", "card", "sub", "one"],
        "ZMod.pow_card_sub_one_eq_one",
    ),
    (
        &["binentropy", "le", "log", "two"],
        "Real.binEntropy_le_log_two",
    ),
    (
        &["inner", "mul", "le", "norm"],
        "inner_mul_le_norm_mul_norm",
    ),
    (&["sum", "range", "id"], "Finset.sum_range_id"),
    (&["lipschitz", "sin"], "Real.lipschitzWith_sin"),
    (&["pi", "lt", "four"], "Real.pi_lt_four"),
];

#[test]
fn most_of_twenty_known_things_are_found() {
    let Some(project) = std::env::var_os("APORIA_LEAN_PROJECT").map(PathBuf::from) else {
        eprintln!("skipped: APORIA_LEAN_PROJECT does not name a project with its packages");
        return;
    };
    assert!(
        project.join(".lake/packages/mathlib").is_dir(),
        "{} has no Mathlib",
        project.display()
    );
    let mut calls: Vec<(&str, String)> = Vec::new();
    for (statement, _) in STATEMENTS {
        calls.push(("find_theorem", format!(r#"{{"statement":"{statement}"}}"#)));
    }
    for (words, _) in WORDS {
        let words: Vec<String> = words.iter().map(|w| format!("\"{w}\"")).collect();
        calls.push((
            "find_theorem",
            format!(r#"{{"words":[{}]}}"#, words.join(",")),
        ));
    }
    // A host stops a model that makes the same call again and again, so there is another one in between.
    let mut calls: Vec<(&str, String)> = calls
        .chunks(4)
        .flat_map(|some| {
            let pause = ("list_files", "{}".to_string());
            some.iter().cloned().chain([pause])
        })
        .collect();
    // What nobody has proven is not found, and no name is made up for it.
    calls.push((
        "find_theorem",
        r#"{"words":["riemann","hypothesis","proven","here"]}"#.to_string(),
    ));
    let ended = investigate(&project, &["lake"], &calls);
    let said = ended.read("find_theorem");
    assert_eq!(said.len(), 21, "{said:#?}");
    let wanted = STATEMENTS
        .iter()
        .map(|s| s.1)
        .chain(WORDS.iter().map(|w| w.1));
    let missed: Vec<(&str, &str)> = wanted
        .zip(&said)
        .filter(|(w, text)| !text.contains(w))
        .map(|(w, text)| (w, *text))
        .collect();
    assert!(missed.len() <= 5, "{missed:#?}");
    eprintln!("found {} of 20", 20 - missed.len());
    assert!(said[20].contains("- none"), "{}", said[20]);
}
