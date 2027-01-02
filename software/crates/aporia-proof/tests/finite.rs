use aporia_ir::Model;
use aporia_proof::finite::{Answer, Problem, check, decide};
use std::fmt::Write as _;

fn model(text: &str) -> Model {
    let out = aporia_dsl::lower::compile("m.ap", text);
    assert!(
        !out.diagnostics.has_errors(),
        "{}",
        out.diagnostics
            .render_all(&aporia_dsl::span::Source::new("m.ap", text))
    );
    out.model
}

/// Colour the edges of the complete graph on `n` points with two colours, no triangle in one colour.
fn ramsey(n: u32) -> Model {
    let mut text = "model ramsey \"x\" {\n".to_string();
    for a in 1..=n {
        for b in a + 1..=n {
            let _ = writeln!(text, "  input e{a}{b} : count in [0, 1]");
        }
    }
    for a in 1..=n {
        for b in a + 1..=n {
            for c in b + 1..=n {
                let _ = writeln!(text, "  require e{a}{b} != e{a}{c} or e{a}{c} != e{b}{c}");
            }
        }
    }
    text.push('}');
    model(&text)
}

fn found(problem: &Problem, answer: Answer) -> Vec<f64> {
    match answer {
        Answer::Found(values) => values,
        Answer::Nothing(_) => panic!("nothing, with {} clauses", problem.clauses.len()),
    }
}

fn refutation(answer: Answer) -> String {
    match answer {
        Answer::Nothing(proof) => proof,
        Answer::Found(values) => panic!("found {values:?}"),
    }
}

#[test]
fn ramsey_of_three_and_three_is_six() {
    // On five points there is a colouring, and on six there is none.
    let five = ramsey(5);
    let (problem, answer) = decide(&five).expect("finite");
    let colours = found(&problem, answer);
    assert_eq!(colours.len(), 10);
    for clause in &problem.clauses {
        assert!(!clause.is_empty());
    }
    let (problem, answer) = decide(&ramsey(6)).expect("finite");
    let proof = refutation(answer);
    check(&problem, &proof).expect("the refutation is right");
}

#[test]
fn a_certificate_with_a_line_taken_out_is_refused() {
    let (problem, answer) = decide(&ramsey(6)).expect("finite");
    let proof = refutation(answer);
    let lines: Vec<&str> = proof.lines().collect();
    assert!(lines.len() > 1);
    for out in 0..lines.len() {
        let mut rest = lines.clone();
        rest.remove(out);
        assert!(
            check(&problem, &rest.join("\n")).is_err(),
            "without line {out}: {}",
            lines[out]
        );
    }
}

#[test]
fn a_refutation_of_one_problem_is_none_of_another() {
    let (_, answer) = decide(&ramsey(6)).expect("finite");
    let proof = refutation(answer);
    let (easier, _) = decide(&ramsey(5)).expect("finite");
    assert!(check(&easier, &proof).is_err());
    assert!(check(&easier, "").is_err());
    assert!(check(&easier, "9999 0 1 2 0").is_err());
}

/// A binary code of length `n`: `words` words that differ in `apart` places at least.
fn code(words: u32, n: u32, apart: u32) -> Model {
    let mut text = "model code \"x\" {\n".to_string();
    for w in 0..words {
        for b in 0..n {
            let _ = writeln!(text, "  input w{w}_{b} : count in [0, 1]");
        }
    }
    for u in 0..words {
        for v in u + 1..words {
            let places: Vec<String> = (0..n)
                .map(|b| format!("abs(w{u}_{b} - w{v}_{b})"))
                .collect();
            let _ = writeln!(text, "  require {} >= {apart}", places.join(" + "));
        }
    }
    text.push('}');
    model(&text)
}

#[test]
fn the_largest_binary_code_of_length_five_and_distance_three_has_four_words() {
    let (problem, answer) = decide(&code(4, 5, 3)).expect("finite");
    let bits = found(&problem, answer);
    let words: Vec<&[f64]> = bits.chunks(5).collect();
    for (at, u) in words.iter().enumerate() {
        for v in &words[at + 1..] {
            assert!(u.iter().zip(*v).filter(|(a, b)| a != b).count() >= 3);
        }
    }
    let (problem, answer) = decide(&code(5, 5, 3)).expect("finite");
    let proof = refutation(answer);
    check(&problem, &proof).expect("the refutation is right");
}

#[test]
fn values_and_choices_and_assumptions() {
    let (problem, answer) = decide(&model(
        "model m \"x\" {\n  input a : count in [1, 9]\n  input b in {2.5, 3.5, 4.5}\n  assume a <= 4\n  require a * b == 14\n}",
    ))
    .expect("finite");
    assert_eq!(found(&problem, answer), vec![4.0, 3.5]);
    let (problem, answer) = decide(&model(
        "model m \"x\" {\n  input a : count in [1, 9]\n  assume a >= 5\n  require a <= 4\n}",
    ))
    .expect("finite");
    let proof = refutation(answer);
    check(&problem, &proof).expect("right");
}

#[test]
fn what_is_not_finite_is_said() {
    let real = model("model m \"x\" {\n  input x in [0, 1]\n  require x >= 0\n}");
    assert!(decide(&real).unwrap_err().contains("`x`"));
}

/// One `or` that names every input, and a rule for some of them that says it is not that one.
fn one_of(inputs: u32, shut: u32) -> Model {
    let mut text = "model one_of \"x\" {\n".to_string();
    for i in 0..inputs {
        let _ = writeln!(text, "  input x{i} : count in [0, 1]");
    }
    let all: Vec<String> = (0..inputs).map(|i| format!("x{i} >= 1")).collect();
    let _ = writeln!(text, "  require {}", all.join(" or "));
    for i in 0..shut {
        let _ = writeln!(text, "  require x{i} == 0");
    }
    text.push('}');
    model(&text)
}

#[test]
fn an_or_over_more_inputs_than_can_be_tried_together() {
    let (problem, answer) = decide(&one_of(40, 39)).expect("finite");
    let values = found(&problem, answer);
    assert_eq!(values.len(), 40);
    assert_eq!(values[39], 1.0);
    let (problem, answer) = decide(&one_of(40, 40)).expect("finite");
    let proof = refutation(answer);
    check(&problem, &proof).expect("right");
}
