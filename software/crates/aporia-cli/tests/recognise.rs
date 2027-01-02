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
fn a_number_is_named_and_called_a_conjecture() {
    let (code, out, err) = aporia(&["recognise", "1.6449340668482264365"]);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.starts_with("1.6449340668482264365 = pi^2 / 6\n"),
        "{out}"
    );
    assert!(
        out.contains("a conjecture") && out.contains("20 digits"),
        "{out}"
    );
}

#[test]
fn nothing_found_is_not_a_success() {
    let (code, out, _) = aporia(&["recognise", "1.8476817400192707408", "--with", "pi,e"]);
    assert_eq!(code, 9, "{out}");
    assert!(out.starts_with("nothing:"), "{out}");
    assert!(out.contains("pi, e"), "{out}");
}

#[test]
fn more_digits_confirm_it_or_do_not() {
    let short = "0.78539816339744830962";
    let long = "0.78539816339744830961566084581987572104929234984378";
    let (code, out, err) = aporia(&["recognise", short, "--with", "pi", "--confirm", long]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("the same form holds to 50 digits"), "{out}");
    // Right for twenty digits and wrong after them.
    let other = "0.78539816339744830962000000000000000000000000000000";
    let (code, out, _) = aporia(&["recognise", short, "--with", "pi", "--confirm", other]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("does not hold to 50 digits"), "{out}");
    // Not the same number at all.
    let (code, _, err) = aporia(&[
        "recognise",
        short,
        "--confirm",
        "0.5000000000000000000000000",
    ]);
    assert_eq!(code, 3, "{err}");
}

#[test]
fn a_program_gets_numbers() {
    let (code, out, _) = aporia(&[
        "recognise",
        "0.60792710185402662866",
        "--with",
        "pi",
        "--json",
    ]);
    assert_eq!(code, 0, "{out}");
    let json = aporia_store::Json::parse(&out).expect("JSON");
    assert_eq!(json.get("is").unwrap().as_str(), Some("6 / pi^2"));
    assert!(json.get("digits_left").is_some());
}

#[test]
fn what_is_not_a_number_or_a_constant_is_said() {
    let (code, _, err) = aporia(&["recognise", "pi"]);
    assert_eq!(code, 3, "{err}");
    let (code, _, err) = aporia(&["recognise", "1.234567890", "--with", "tau"]);
    assert_eq!(code, 2, "{err}");
    assert!(
        err.contains("pi") && err.contains("gamma"),
        "it lists them: {err}"
    );
    let (code, _, _) = aporia(&["recognise"]);
    assert_eq!(code, 2);
}
