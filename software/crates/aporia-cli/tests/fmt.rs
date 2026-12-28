//! `aporia fmt` (#277): one form, and the same model.

use aporia_cli::fmt::formatted;
use aporia_dsl::lower::compile_as_before;
use std::path::{Path, PathBuf};
use std::process::Command;

fn models(folder: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_none_or(|n| n != "target") {
                models(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "ap") {
            out.push(path);
        }
    }
}

#[test]
fn every_model_here_stays_the_same_model() {
    let mut all = Vec::new();
    models(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        &mut all,
    );
    let mut compared = 0;
    for path in &all {
        let text = std::fs::read_to_string(path).unwrap();
        let name = path.display().to_string();
        // Some are there because they cannot be read.
        let Ok(new) = formatted(&name, &text) else {
            continue;
        };
        assert_eq!(
            formatted(&name, &new).unwrap(),
            new,
            "{name}: twice is not once"
        );
        let model = |text: &str| {
            let compiled = compile_as_before("m.ap", text);
            let messages = compiled.diagnostics.items.len();
            (
                compiled.into_model().map(|m| aporia_ir::to_text(&m)),
                messages,
            )
        };
        assert_eq!(model(&text), model(&new), "{name}");
        compared += 1;
    }
    assert!(compared > 200, "only {compared} of {}", all.len());
}

#[test]
fn the_laws_of_the_catalogue_have_that_form() {
    let mut all = Vec::new();
    models(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../domains"),
        &mut all,
    );
    let write = std::env::var_os("APORIA_WRITE_TABLES").is_some();
    let mut other = Vec::new();
    for path in all {
        let text = std::fs::read_to_string(&path).unwrap();
        let new = formatted(&path.display().to_string(), &text).unwrap();
        if new != text {
            if write {
                std::fs::write(&path, new).unwrap();
            }
            other.push(path);
        }
    }
    assert!(write || other.is_empty(), "run `aporia fmt` on {other:?}");
}

#[test]
fn the_colours_of_an_editor_are_the_words_of_the_compiler() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../editors/vscode/syntaxes/aporia.tmLanguage.json");
    let made = aporia_verdict::grammar::textmate();
    if std::env::var_os("APORIA_WRITE_TABLES").is_some() {
        std::fs::write(&path, &made).unwrap();
    }
    let there = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\r\n", "\n");
    let how = "APORIA_WRITE_TABLES=1 cargo test --release -p aporia-cli --test fmt";
    assert!(
        made == there,
        "{} is old, make it with {how}",
        path.display()
    );
}

#[test]
fn the_command_writes_checks_and_refuses() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("fmt");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let aporia = |args: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_aporia"));
        let out = command
            .current_dir(&dir)
            .arg("fmt")
            .args(args)
            .output()
            .unwrap();
        out.status.code()
    };
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    let crooked = "model a{\r\ninput x in [0,1]\r\nrequire x<=1}\r\n";
    std::fs::write(dir.join("a.ap"), crooked).unwrap();
    assert_eq!(aporia(&["--check", "a.ap"]), Some(8));
    assert_eq!(read("a.ap"), crooked, "--check writes nothing");
    assert_eq!(aporia(&["a.ap"]), Some(0));
    // The ends of lines stay what they were.
    let wanted = "model a {\r\n  input x in [0, 1]\r\n  require x <= 1 }\r\n";
    assert_eq!(read("a.ap"), wanted);
    assert_eq!(aporia(&["--check", "a.ap"]), Some(0));
    let broken = "model a { let b = \u{221a}2 }";
    std::fs::write(dir.join("b.ap"), broken).unwrap();
    assert_eq!(aporia(&["b.ap"]), Some(3));
    assert_eq!(read("b.ap"), broken);
    assert_eq!(aporia(&[]), Some(2));
    assert_eq!(aporia(&["--all", "a.ap"]), Some(2));
    assert_eq!(aporia(&["none.ap"]), Some(3));
}
