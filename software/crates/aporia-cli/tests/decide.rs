use std::process::Command;

fn aporia(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .args(args)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("the binary starts");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_colouring_is_found_on_five_points_and_none_on_six() {
    let (code, out, err) = aporia(&["decide", "examples/finite/ramsey-3-3-on-5.ap"]);
    assert_eq!(code, 0, "{out}{err}");
    assert!(out.starts_with("found: "), "{out}");
    assert!(out.contains("e12 = "), "{out}");
    let (code, out, err) = aporia(&["decide", "examples/finite/ramsey-3-3-on-6.ap"]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(out.starts_with("none: "), "{out}");
}

#[test]
fn the_proof_is_written_and_checked_and_a_shorter_one_refused() {
    let dir = std::env::temp_dir().join(format!("aporia-decide-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let proof = dir.join("r33.lrat");
    let cnf = dir.join("r33.cnf");
    let model = "examples/finite/ramsey-3-3-on-6.ap";
    let (code, out, err) = aporia(&[
        "decide",
        model,
        "--proof",
        proof.to_str().unwrap(),
        "--cnf",
        cnf.to_str().unwrap(),
    ]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(
        std::fs::read_to_string(&cnf)
            .expect("written")
            .starts_with("p cnf 15 40\n")
    );
    let (code, out, err) = aporia(&["decide", model, "--check", proof.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}{err}");
    let all = std::fs::read_to_string(&proof).expect("written");
    let fewer: Vec<&str> = all.lines().skip(1).collect();
    std::fs::write(&proof, fewer.join("\n")).expect("written");
    let (code, out, _) = aporia(&["decide", model, "--check", proof.to_str().unwrap()]);
    assert_eq!(code, 1, "{out}");
    assert!(out.starts_with("refused: "), "{out}");
    std::fs::remove_dir_all(&dir).expect("removed");
}

#[test]
fn an_answer_for_a_program_and_what_is_not_finite() {
    let (code, out, _) = aporia(&["decide", "examples/finite/ramsey-3-3-on-5.ap", "--json"]);
    assert_eq!(code, 0, "{out}");
    let json = aporia_store::Json::parse(&out).expect("JSON");
    assert_eq!(json.get("answer").unwrap().as_str(), Some("found"));
    assert!(json.get("values").unwrap().get("e45").is_some());
    let (code, _, err) = aporia(&["decide", "examples/finite/nothing-here.ap"]);
    assert_eq!(code, 3, "{err}");
    let (code, _, err) = aporia(&["decide"]);
    assert_eq!(code, 2, "{err}");
}
