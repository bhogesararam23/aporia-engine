//! `check_proof`, the agent's way to see what a proof in Lean rests on, through the real binary, the box and Lean.
//!
//! It needs `lake`. The job of `.github/workflows/lean.yml` has it and sets `APORIA_REQUIRE_LEAN`, so there a missing
//! Lean is a failure and not a skipped test.
#![cfg(unix)]

mod common;
use common::Temp;
mod scripted;
use scripted::investigate;

const TEXT: &str = "def double (n : Nat) : Nat := n + n\n\n\
                    theorem double_two : double 2 = 4 := rfl\n\n\
                    theorem double_le (n : Nat) : n ≤ double n := Nat.le_add_left n n\n";

fn lean_is_here() -> bool {
    let found = std::process::Command::new("lake")
        .arg("--version")
        // Where a version of Lean is named, because there may be none for everywhere else.
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../lean"))
        .output()
        .is_ok_and(|out| out.status.success());
    assert!(
        found || std::env::var_os("APORIA_REQUIRE_LEAN").is_none(),
        "APORIA_REQUIRE_LEAN is set and `lake` does not start"
    );
    found
}

fn check(theorem: &str) -> (&'static str, String) {
    (
        "check_proof",
        format!(r#"{{"theorem":"{theorem}","module":"Small"}}"#),
    )
}

/// Put `new` in the place of `old` in the file.
fn edit(old: &str, new: &str) -> (&'static str, String) {
    let quoted = |s: &str| {
        s.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    };
    let (old, new) = (quoted(old), quoted(new));
    (
        "edit_file",
        format!(r#"{{"path":"Small.lean","old_text":"{old}","new_text":"{new}"}}"#),
    )
}

#[test]
fn a_weaker_statement_an_admitted_lemma_and_an_axiom_are_said_first() {
    if !lean_is_here() {
        eprintln!("skipped: no Lean here");
        return;
    }
    let temp = Temp::new("check-proof");
    let project = temp.path().join("project");
    std::fs::create_dir_all(&project).expect("directory");
    let version = include_str!("../../../lean/lean-toolchain");
    let lakefile =
        "name = \"small\"\ndefaultTargets = [\"Small\"]\n\n[[lean_lib]]\nname = \"Small\"\n";
    for (name, text) in [
        ("lean-toolchain", version),
        ("lakefile.toml", lakefile),
        ("Small.lean", TEXT),
    ] {
        std::fs::write(project.join(name), text).expect("file");
    }
    let whole = "n ≤ double n := Nat.le_add_left n n";
    let admitted = "n ≤ double n := sorry";
    let weaker = "n ≤ n + n + 1 := by omega";
    let trusted = "n ≤ double n := trust n";
    let axiom = "axiom trust (n : Nat) : n ≤ double n\n\ntheorem double_two";
    let compiled = "double 2 = 4 := by native_decide";
    let ended = investigate(
        &project,
        &["lake"],
        &[
            check("double_le"),
            edit(whole, admitted),
            check("double_le"),
            edit(admitted, weaker),
            check("double_le"),
            edit(weaker, trusted),
            edit("theorem double_two", axiom),
            check("double_le"),
            edit("double 2 = 4 := rfl", compiled),
            check("double_two"),
            edit("Nat := n + n", "Nat := 2 * n"),
            check("double_two"),
            check("nobody"),
        ],
    );
    let said = ended.read("check_proof");
    let first = |i: usize| {
        let text: &str = said.get(i).copied().unwrap_or_default();
        // A failure begins with its class.
        text.lines().next().unwrap_or_default().to_string()
    };
    for (i, wanted) in [
        "double_le: proven",
        "`sorry`",
        "THE STATEMENT WAS CHANGED",
        "an axiom that is not of Lean itself: trust",
        "believed to the compiler",
        "THE STATEMENT MEANS SOMETHING ELSE NOW: double",
        "nothing named `nobody`",
    ]
    .iter()
    .enumerate()
    {
        assert!(first(i).contains(wanted), "{i}: {wanted}\n{said:#?}");
    }
    assert!(said[0].contains("- double in Small"), "{}", said[0]);
    assert!(said[2].contains("n ≤ double n"), "{}", said[2]);
}
