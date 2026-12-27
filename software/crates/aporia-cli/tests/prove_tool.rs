//! `prove_model`, the agent's way to decide a rule for every input, through the real binary and the box.

mod common;
use common::Temp;
mod scripted;
use scripted::investigate;

const MODEL: &str = "model decay \"\" {\n  input dt in [0.001, 0.6]\n  state e = 1.0\n  loop 41 {\n    \
                     advance e = e - 2 * e * dt\n  }\n  let last = e\n  require last > 0\n}\n";

fn prove(arguments: &str) -> (&'static str, String) {
    ("prove_model", arguments.to_string())
}

#[test]
fn a_broken_rule_is_a_failure_that_says_where_and_a_repair_is_proven() {
    let temp = Temp::new("prove-tool");
    let project = temp.path().join("project");
    std::fs::create_dir_all(&project).expect("directory");
    std::fs::write(project.join("decay.ap"), MODEL).expect("model");
    let edit = r#"{"path":"decay.ap","old_text":"[0.001, 0.6]","new_text":"[0.001, 0.4]"}"#;

    let ended = investigate(
        &project,
        &[],
        &[
            prove(r#"{"model":"decay.ap"}"#),
            ("edit_file", edit.to_string()),
            prove(r#"{"model":"decay.ap"}"#),
            prove(r#"{"model":"decay.ap","reading":"binary64"}"#),
            prove(r#"{"model":"decay.ap","reading":"decimal"}"#),
            prove(r#"{"model":"../decay.ap"}"#),
            prove(r#"{"model":"notes.md"}"#),
        ],
    );

    let said = ended.read("prove_model");
    assert!(
        said[0].contains("a rule is broken for some inputs")
            && said[0].contains("broken     dt in"),
        "{}",
        said[0]
    );
    assert!(
        said[1].contains("every rule is proven for every input"),
        "{}",
        said[1]
    );
    // And what was proven is said back: the step goes on being harmless up to 1/2, as the theory has it.
    assert!(
        said[1].contains("for every dt from 0.001 to 0.4: last > 0")
            && said[1].contains("dt above 0.4: it stops being true at 0.5"),
        "{}",
        said[1]
    );
    // Rounded arithmetic is harder to follow, and that is not called a proof.
    assert!(said[2].contains("left undecided"), "{}", said[2]);
    assert!(said[3].contains("reading"), "{}", said[3]);
    assert!(!said[4].contains("proven"), "{}", said[4]);
    assert!(said[5].contains("not a .ap model"), "{}", said[5]);
    // The report quotes the verdict, and a proof of the one reading does not stand for the other.
    assert!(
        ended
            .report
            .contains("`prove_model decay.ap (binary64)` [I6]: not proven: nothing is known"),
        "{}",
        ended.report
    );
}
