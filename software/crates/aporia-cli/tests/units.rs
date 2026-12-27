//! Units, from the text of a model to what the commands say about it (#266, #267).

use std::path::PathBuf;
use std::process::Command;

/// Write the model, run `aporia` on it, and give back the exit status with everything it printed.
fn aporia(name: &str, body: &str, args: &[&str]) -> (Option<i32>, String) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("units");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.ap"));
    std::fs::write(&path, format!("model {name} \"\" {{\n{body}\n}}\n")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_aporia"));
    command.current_dir(&dir).arg(args[0]).arg(&path);
    let out = command.args(&args[1..]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    (out.status.code(), text.into_owned())
}

#[test]
fn a_sum_of_kilometres_and_metres_gets_no_verdict() {
    let body = " input a : km in [1, 1.0001]\n input b : m in [1, 1.0001]\n let y = a + b\n require y <= 2.1";
    let (status, text) = aporia("mixed", body, &["prove"]);
    assert_eq!(status, Some(3), "{text}");
    assert!(!text.contains("PROVEN"), "{text}");
    assert!(
        text.contains("convert one of them, for example `(... to m)`"),
        "{text}"
    );

    let body = body
        .replace("a + b", "(a to m) + b")
        .replace("y <= 2.1", "y >= 1001");
    let (status, text) = aporia("converted", &body, &["prove"]);
    assert_eq!(status, Some(0), "{text}");
}

const BRAKING: &str = " input v : km/h in [0, 50]\n input a : m/s^2 in [4.5, 10]\n \
     let d = (v to m/s)^2 / (2 * a) + 2 cm\n require d <= 0.025 km\n require d in [-1 m, 30 m]";

#[test]
fn a_statement_is_said_back_in_the_units_it_was_written_in() {
    let (status, text) = aporia("braking", BRAKING, &["examine"]);
    assert_eq!(status, Some(0), "{text}");
    for part in [
        "for every v from 0 to 50 km/h and every a from 4.5 to 10 m/s^2: d <= 0.025 km",
        "rule   d <= 30 m",
        "both sides are measured in m\n",
    ] {
        assert!(text.contains(part), "{part} is missing:\n{text}");
    }
}

#[test]
fn lean_gets_the_numbers_the_prover_had() {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("units");
    std::fs::create_dir_all(&dir).unwrap();
    let lean = dir.join("braking.lean");
    let (status, text) = aporia(
        "braking_lean",
        BRAKING,
        &["prove", "--lean", lean.to_str().unwrap()],
    );
    assert_eq!(status, Some(0), "{text}");
    let text = std::fs::read_to_string(&lean).unwrap();
    for part in [
        "(v * 5 / 18) ^ 2 / (2 * a) + 0.02",
        "d ≤ 25",
        "d ≥ -1",
        "d ≤ 30",
    ] {
        assert!(text.contains(part), "{part} is missing:\n{text}");
    }
}
