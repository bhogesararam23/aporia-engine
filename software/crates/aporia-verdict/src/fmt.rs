//! `aporia fmt`: one way to write a model down.

use crate::model::{Exit, load_model};
use crate::refuse::unknown_flag;
use aporia_dsl::format::format;
use aporia_dsl::span::Source;
use std::io::{Read, Write};
use std::path::Path;

/// The command. Returns what the process should exit with.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let mut only_check = false;
    let mut files = Vec::new();
    for flag in flags {
        match flag.as_str() {
            "--check" => only_check = true,
            "-" => files.push(flag),
            other if other.starts_with('-') => {
                let _ = writeln!(err, "aporia: {}", unknown_flag(other, "--check"));
                return Exit::Usage;
            }
            _ => files.push(flag),
        }
    }
    if files.is_empty() {
        let _ = writeln!(
            err,
            "aporia: fmt needs a model file, e.g. aporia fmt model.ap, or `-` for standard input"
        );
        return Exit::Usage;
    }
    let mut worst = Exit::Clean;
    for path in files {
        let done = if path == "-" {
            from_standard_input(only_check, out)
        } else {
            one(Path::new(path), only_check, out)
        };
        match done {
            Ok(false) if worst == Exit::Clean => worst = Exit::Differing,
            Ok(_) => {}
            Err(message) => {
                let _ = writeln!(err, "aporia: {message}");
                worst = Exit::Input;
            }
        }
    }
    worst
}

/// The text in its one form, with the ends of lines that it had.
///
/// # Errors
/// When it cannot be read, with the place.
pub fn formatted(path: &str, text: &str) -> Result<String, String> {
    let source = Source::new(path, text.replace("\r\n", "\n"));
    let out = format(path, source.text())
        .map_err(|wrong| format!("{path} was not formatted:\n{}", wrong.render_all(&source)))?;
    Ok(if text.contains("\r\n") {
        out.replace('\n', "\r\n")
    } else {
        out
    })
}

fn from_standard_input(only_check: bool, out: &mut dyn Write) -> Result<bool, String> {
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| format!("cannot read standard input: {e}"))?;
    let new = formatted("standard input", &text)?;
    if only_check {
        return Ok(new == text);
    }
    let _ = write!(out, "{new}");
    Ok(true)
}

/// `Ok(false)` when it only had to be said that the file has another form.
fn one(path: &Path, only_check: bool, out: &mut dyn Write) -> Result<bool, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let new = formatted(&path.display().to_string(), &text)?;
    if new == text {
        return Ok(true);
    }
    if only_check {
        let _ = writeln!(out, "{} is not formatted", path.display());
        return Ok(false);
    }
    // A model that compiled has to be the same model afterwards.
    let before = load_model(path).ok();
    if let Some(before) = before {
        let after = crate::model::compile_beside(path, new.clone())?;
        if aporia_ir::to_text(&after.model) != aporia_ir::to_text(&before.model) {
            return Err(format!(
                "{} was not changed: formatted it would be another model. This is a mistake of the program, \
                 please report it",
                path.display()
            ));
        }
    }
    std::fs::write(path, new).map_err(|e| format!("{} was not written: {e}", path.display()))?;
    let _ = writeln!(out, "{} formatted", path.display());
    Ok(true)
}
