//! `aporia new`: a first model that is proven as it stands, with a comment beside each line.

use crate::model::Exit;
use crate::refuse::unknown_flag;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The model. A test proves it, and proves that the change its last comment invites breaks it.
const FIRST: &str = "\
# aporia prove NAME.ap      is the rule true for every input?
# aporia examine NAME.ap    says it back in words, with its units
# The whole language is on one page: documentation/language.md

model NAME \"a car that reacts in one second stops within 50 m\" {
  const gravity = 9.81 m/s^2           # a number that does not vary

  input speed : km/h in [10, 60]       # quantities that do, with the range that is asked about
  input grip in [0.6, 0.8]             # the friction of the tyres: 0.7 is a dry road

  let v = speed to m/s                 # what follows from them
  let distance = v * 1 s + v^2 / (2 * grip * gravity)

  require distance <= 50 m             # what should be true. Try 70 km/h above: up to where does it hold?
}
";

/// The command. Returns what the process should exit with.
pub fn command(flags: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let [name] = flags else {
        let _ = writeln!(
            err,
            "aporia: new takes the name of the model, e.g. aporia new stopping"
        );
        return Exit::Usage;
    };
    if name.starts_with('-') {
        let _ = writeln!(err, "aporia: {}", unknown_flag(name, ""));
        return Exit::Usage;
    }
    let path = if Path::new(name).extension().is_some_and(|e| e == "ap") {
        PathBuf::from(name)
    } else {
        PathBuf::from(format!("{name}.ap"))
    };
    let word: String = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if !word.starts_with(|c: char| c.is_ascii_alphabetic()) {
        let _ = writeln!(
            err,
            "aporia: a model's name begins with a letter, and `{word}` does not"
        );
        return Exit::Usage;
    }
    let shown = path.display().to_string();
    let text = FIRST
        .replace("model NAME", &format!("model {word}"))
        .replace("NAME.ap", &shown);
    // Never over a file that is there.
    let written = std::fs::File::create_new(&path).and_then(|mut f| f.write_all(text.as_bytes()));
    if let Err(e) = written {
        let _ = writeln!(err, "aporia: {shown} was not written: {e}");
        return Exit::Input;
    }
    let _ = writeln!(
        out,
        "{shown} is there. Next:\n\n  aporia prove {shown}      is its rule true for every input?\n  \
         aporia examine {shown}    says it back in words, and where it stops being true\n\nThen open it and \
         change it. More to start from: `aporia domains` lists laws, and `aporia domains\nshow NAME` prints one."
    );
    Exit::Clean
}
