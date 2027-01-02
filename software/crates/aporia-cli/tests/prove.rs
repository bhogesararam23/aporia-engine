//! `aporia prove` through the real binary.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn aporia(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .args(args)
        .output()
        .expect("the binary starts");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn corpus(entry: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks");
    root.join(entry).join("model.ap").display().to_string()
}

#[test]
fn a_rule_that_holds_for_every_input_exits_with_zero() {
    let (code, out, _) = aporia(&["prove", &corpus("aerospace/projectile_clean")]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out.matches("PROVEN for every input").count(), 2, "{out}");
    assert!(
        out.contains("IEEE 754 does not promise that"),
        "it calls sin, and has to say what it assumes: {out}"
    );
    assert!(out.contains("No proof assistant has checked it"), "{out}");
}

#[test]
fn a_rule_that_is_broken_somewhere_exits_with_one_and_says_where() {
    let model = corpus("ode/euler_decay");
    let (code, out, _) = aporia(&["prove", &model, "--reading", "real", "--boxes", "2000"]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("holds      dt in [0.001, 0.49999"), "{out}");
    assert!(out.contains("broken     dt in [0.5"), "{out}");
    assert!(
        !out.contains("binary64"),
        "only one reading was asked for: {out}"
    );
}

#[test]
fn what_is_left_undecided_is_not_a_success() {
    // The two sides are nearly the same everywhere, and nothing here sees that they are.
    let model = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("undecided.ap");
    let text = "model m \"\" {\n input x in [1, 3]\n input y in [1, 3]\n let gap = sin(x * y) - sin(y * x + 1e-13)\n \
                require gap <= 2e-13\n}\n";
    std::fs::write(&model, text).unwrap();
    let (code, out, _) = aporia(&["prove", &model.display().to_string(), "--boxes", "50"]);
    assert_eq!(code, 9, "{out}");
    assert!(out.contains("undecided for 100%"), "{out}");
}

#[test]
fn a_model_can_be_read_from_standard_input_and_answered_to_a_program() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .args(["prove", "-", "--json", "--reading", "real"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    let text = "model means \"\" {\n input x in [0, 4]\n input y in [0, 4]\n \
                let gap = (x + y) * (x + y) - 4 * x * y\n require gap >= 0\n}\n";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let json = aporia_store::Json::parse(&String::from_utf8_lossy(&out.stdout)).expect("JSON");
    let rule = &json.get("rules").unwrap().as_array().unwrap()[0];
    assert_eq!(rule.get("reading").unwrap().as_str(), Some("real"));
    // (x + y)^2 - 4xy = (x - y)^2 is never negative, but the arithmetic does not know that identity:
    // whatever it says, it must not say "broken".
    assert_eq!(rule.get("broken").unwrap().as_f64(), Some(0.0));
    assert!(rule.get("holds").unwrap().as_f64().unwrap() > 0.9);
}

#[test]
fn what_cannot_be_proven_is_refused_with_a_reason() {
    let dir = std::env::temp_dir().join(format!("aporia-prove-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("m.ap");
    std::fs::write(&file, "model m \"\" {\n input x in [0, 1]\n let y = x\n}\n").unwrap();
    let (code, _, err) = aporia(&["prove", &file.display().to_string()]);
    assert_eq!(code, 3, "{err}");
    assert!(err.contains("declares no `require`"), "{err}");
    let (code, _, err) = aporia(&["prove", &file.display().to_string(), "--readings", "real"]);
    assert_eq!(code, 2);
    assert!(err.contains("did you mean `--reading`"), "{err}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_rule_that_holds_in_part_says_exactly_when() {
    let model = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("euler_step.ap");
    let text = "model euler_step \"\" {\n input step in [0, 0.08]\n let growth = abs(1 - 50 * step)\n \
                require growth <= 1\n}\n";
    std::fs::write(&model, text).unwrap();
    let model = model.display().to_string();
    let (code, out, _) = aporia(&["prove", &model]);
    assert_eq!(code, 1, "{out}");
    // A statement about the real numbers, said once and under that reading.
    assert_eq!(
        out.matches("exactly when  step <= 0.04").count(),
        1,
        "{out}"
    );
    let real = out.find("in the real numbers").unwrap();
    let machine = out.find("as binary64 calculates").unwrap();
    let said = out.find("exactly when").unwrap();
    assert!(real < said && said < machine, "{out}");
    let (_, out, _) = aporia(&["prove", &model, "--json"]);
    let json = aporia_store::Json::parse(&out).expect("JSON");
    let rules = json.get("rules").unwrap().as_array().unwrap();
    let when = rules[0].get("holds_exactly_when").unwrap();
    assert_eq!(
        when.get("condition").unwrap().as_str(),
        Some("step <= 0.04")
    );
    assert_eq!(when.get("shown_by").unwrap().as_str(), Some("solving"));
    assert_eq!(
        rules[1].get("holds_exactly_when"),
        Some(&aporia_store::Json::Null)
    );
}
