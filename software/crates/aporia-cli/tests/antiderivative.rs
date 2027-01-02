use std::process::Command;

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

#[test]
fn a_right_one_says_so_and_how() {
    let (code, out, err) = aporia(&[
        "antiderivative",
        "atan(x)",
        "--of",
        "1 / (1 + x^2)",
        "--from",
        "-3",
        "--to",
        "3",
    ]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.starts_with("right: "), "{out}");
    assert!(out.contains("proven"), "{out}");
}

#[test]
fn a_wrong_one_says_where() {
    let (code, out, _) = aporia(&[
        "antiderivative",
        "2 / sqrt(3) * atan(tan(x / 2) / sqrt(3))",
        "--of",
        "1 / (2 + cos(x))",
        "--from",
        "0",
        "--to",
        "6",
    ]);
    assert_eq!(code, 1, "{out}");
    assert!(out.starts_with("wrong: "), "{out}");
    assert!(out.contains("breaks near x = 3.1415926"), "{out}");
    assert!(out.contains("right from 0 to 3.14159"), "{out}");
    assert!(out.contains("and from 3.14159"), "{out}");
}

#[test]
fn another_name_for_the_variable_and_an_answer_for_a_program() {
    let (code, out, _) = aporia(&[
        "antiderivative",
        "t^2",
        "--of",
        "t",
        "--variable",
        "t",
        "--from",
        "1",
        "--to",
        "2",
        "--json",
    ]);
    assert_eq!(code, 1, "{out}");
    let json = aporia_store::Json::parse(&out).expect("JSON");
    assert_eq!(json.get("verdict").unwrap().as_str(), Some("wrong"));
    assert_eq!(json.get("derivative").unwrap().as_str(), Some("2 * t"));
    assert!(!json.get("differs").unwrap().as_array().unwrap().is_empty());
}

#[test]
fn what_is_missing_is_said() {
    let (code, _, err) = aporia(&["antiderivative", "atan(x)"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("--of"), "{err}");
    let (code, _, err) = aporia(&[
        "antiderivative",
        "floor(x)",
        "--of",
        "0",
        "--from",
        "0",
        "--to",
        "1",
    ]);
    assert_eq!(code, 3, "{err}");
}
