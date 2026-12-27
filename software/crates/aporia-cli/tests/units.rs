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
    let _ = std::fs::remove_file(&lean);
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

/// Everything the language got at once, and the second program works it out again on its own.
#[test]
fn the_second_program_reads_the_new_language_by_itself() {
    let body = " const g = 9.81 m/s^2\n fn distance(v : m/s, a : m/s^2) : m = v^2 / (2 * a)\n \
        input v : km/h in [0, 60]\n input friction in [0.5, 0.9]\n \
        let d = if v > 0.3 km/h then distance(v to m/s, friction * g) else 0 m\n \
        let root = if v >= 7.3 then sqrt(v / (1 km/h) - 7.3) else 0\n \
        let series = sum(k in 1..4 : friction^k / k)\n state left : m = 100\n \
        loop k in 1..3 {\n advance left = left - k * 1 m\n }\n let rest = left\n \
        require 0 <= d <= 0.03 km\n require root <= 8\n require series <= 1.75\n require 94 <= rest <= 94";
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("units");
    std::fs::create_dir_all(&dir).unwrap();
    let certificate = dir.join("everything.json");
    let _ = std::fs::remove_file(&certificate);
    let args = [
        "prove",
        "--reading",
        "real",
        "--certificate",
        certificate.to_str().unwrap(),
    ];
    let (status, text) = aporia("everything", body, &args);
    assert_eq!(status, Some(0), "{text}");
    let checker = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../checker/aporia_check.py");
    let python = if cfg!(windows) { "python" } else { "python3" };
    let Ok(ran) = Command::new(python).arg(checker).arg(&certificate).output() else {
        eprintln!("skipped: there is no {python} here");
        return;
    };
    let said = String::from_utf8_lossy(&ran.stdout) + String::from_utf8_lossy(&ran.stderr);
    assert!(ran.status.success() && said.contains("accepted"), "{said}");
}
