//! `aporia examine`: what a statement says, and what gives a wrong one away.

use aporia_store::Json;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static NUMBER: AtomicU32 = AtomicU32::new(0);

/// Examine a model given as the lines of its body.
fn examine(body: &str, flags: &[&str]) -> (Option<i32>, String) {
    let number = NUMBER.fetch_add(1, Ordering::Relaxed);
    let name = format!("aporia-examine-{}-{number}.ap", std::process::id());
    let path: PathBuf = std::env::temp_dir().join(name);
    std::fs::write(&path, format!("model m \"\" {{\n{body}\n}}\n")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .arg("examine")
        .arg(&path)
        .args(flags)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    (
        out.status.code(),
        said + &String::from_utf8_lossy(&out.stderr),
    )
}

#[test]
fn the_statement_is_said_back_with_its_border() {
    let (code, said) = examine(
        "input v : m/s in [1, 10]\n input n : count in {1, 2}\n let e = v * v * n\n require e <= 200",
        &[],
    );
    assert_eq!(code, Some(0), "{said}");
    for line in [
        "for every v from 1 to 10 m/s and every n among 1, 2: e <= 200",
        "both sides are measured in m^2/s^2",
        "the two sides meet at v = 10, n = 2",
        "v above 10: it stops being true at 10",
    ] {
        assert!(said.contains(line), "{line}: {said}");
    }
}

#[test]
fn a_bound_that_is_weaker_than_it_could_be_is_pointed_out() {
    let (_, right) = examine("input x in [0.1, 3]\n let y = sin(x)\n require y <= 1", &[]);
    assert!(right.contains("the two sides meet"), "{right}");
    let (_, weak) = examine("input x in [0.1, 3]\n let y = sin(x)\n require y <= 2", &[]);
    assert!(
        weak.contains("so there are always at least 1") && weak.contains("50% of the larger"),
        "{weak}"
    );
    assert!(
        weak.contains("LOOK AT   it stays true a hundred times"),
        "{weak}"
    );
}

#[test]
fn an_input_without_effect_and_a_rule_that_is_broken() {
    let body = "input x in [0, 2]\n input lost in [0, 1]\n state s = 0.0\n loop 3 {\n advance s = s + x\n }\n \
                let y = s\n require y <= 3";
    let (code, said) = examine(body, &[]);
    assert_eq!(code, Some(1), "{said}");
    assert!(
        said.contains("`lost` makes no difference") && !said.contains("`x` makes"),
        "{said}"
    );
    assert!(said.contains("BROKEN    for example at x = "), "{said}");
    assert!(said.contains("worst     at x = 2"), "{said}");
    // How often a loop runs is an effect as well.
    let (_, said) = examine(
        "input n : count in [1, 5]\n state s = 0.0\n loop n {\n advance s = s + 1\n }\n let y = s\n require y <= 5",
        &[],
    );
    assert!(!said.contains("makes no difference"), "{said}");
}

#[test]
fn a_program_gets_the_same() {
    let (code, said) = examine(
        "input x in [-0.9, 3]\n let gap = x - ln(1 + x)\n require gap >= 0",
        &["--json"],
    );
    assert_eq!(code, Some(0));
    let json = Json::parse(&said).expect("JSON");
    let rule = &json.get("rules").unwrap().as_array().unwrap()[0];
    let below = &rule.get("beyond").unwrap().as_array().unwrap()[0];
    assert_eq!(below.get("side").and_then(Json::as_str), Some("below"));
    let border = below.get("broken_from").and_then(Json::as_f64).unwrap();
    assert!((border + 1.0).abs() < 1e-3, "{border}");
    let (code, said) = examine("input x in [0, 1]\n let y = x", &[]);
    assert_eq!(code, Some(3), "{said}");
    assert!(said.contains("states nothing"), "{said}");
}
