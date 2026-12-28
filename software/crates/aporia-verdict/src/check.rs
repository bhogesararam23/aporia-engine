//! `aporia check`: does the text compile? Nothing is proven and nothing is run, so it answers at once.

use crate::model::{Exit, load_model};
use crate::refuse::unknown_flag;
use std::io::Write;
use std::path::Path;

/// The command. Returns what the process should exit with.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    if let Some(flag) = flags.iter().find(|f| f.starts_with('-')) {
        let _ = writeln!(err, "aporia: {}", unknown_flag(flag, ""));
        return Exit::Usage;
    }
    if flags.is_empty() {
        let _ = writeln!(
            err,
            "aporia: check needs a model file, e.g. aporia check model.ap"
        );
        return Exit::Usage;
    }
    let mut all_compile = true;
    for path in flags {
        match load_model(Path::new(path)) {
            Ok(loaded) => {
                for notice in &loaded.notices {
                    let _ = writeln!(err, "{notice}");
                }
                let model = &loaded.model;
                let _ = writeln!(
                    out,
                    "{path} compiles: {}, {}",
                    counted(model.params.len(), "input"),
                    counted(model.constraints.len(), "rule")
                );
            }
            Err(message) => {
                all_compile = false;
                let _ = writeln!(err, "aporia: {message}");
            }
        }
    }
    if all_compile {
        Exit::Clean
    } else {
        Exit::Input
    }
}

fn counted(n: usize, what: &str) -> String {
    match n {
        0 => format!("no {what}"),
        1 => format!("1 {what}"),
        _ => format!("{n} {what}s"),
    }
}
