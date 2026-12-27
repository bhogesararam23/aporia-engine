//! The other models that a model uses, put behind it in one text.
//!
//! What is archived, written into a certificate and read by the second checker is that one text. So a file that is
//! changed later, or a law that is, cannot change an old result, and nobody has to have the same files.

use crate::domains::catalogue;
use aporia_dsl::library::wanted;
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};

/// More than this in one text is a mistake.
const MOST: usize = 100;

/// `text` with every model it uses behind it, and the names of these with where they came from. `beside` is the folder
/// of the file; without one only laws of the catalogue can be used.
///
/// # Errors
/// When a file that is named cannot be used, and why.
pub fn gather(
    path: &str,
    text: String,
    beside: Option<&Path>,
) -> Result<(String, Vec<String>), String> {
    // A text that cannot be read is for the compiler to refuse.
    let Ok(first) = wanted(path, &text) else {
        return Ok((text, Vec::new()));
    };
    let mut known = first.models;
    let mut used = Vec::new();
    let mut out = text;
    let mut waiting: Vec<_> = first
        .uses
        .into_iter()
        .map(|u| (u, beside.map(Path::to_path_buf)))
        .collect();
    while !waiting.is_empty() {
        let (stmt, folder) = waiting.remove(0);
        if known.contains(&stmt.name) {
            continue;
        }
        if known.len() > MOST {
            return Err(format!("{path} uses more than {MOST} other models"));
        }
        let (from, text, folder) = match &stmt.path {
            Some(file) => {
                let folder = folder.ok_or_else(|| {
                    format!(
                        "`use \"{file}\"` looks beside the file of the model, and this one has none"
                    )
                })?;
                let at = inside(file, &folder, beside)?;
                let text = std::fs::read_to_string(&at)
                    .map_err(|e| format!("cannot read {}, which {path} uses: {e}", at.display()))?;
                let own = at.parent().map(Path::to_path_buf);
                (file.clone(), text.replace("\r\n", "\n"), own)
            }
            None => match law(&stmt.name) {
                Some(text) => ("the catalogue".to_string(), text.to_string(), None),
                // The compiler says that there is none.
                None => continue,
            },
        };
        let read = wanted(&from, &text)
            .map_err(|e| format!("{from}, which {path} uses, cannot be read:\n{e}"))?;
        if read.models[0] != stmt.name {
            return Err(format!(
                "the model in {from} is called `{}`; one that is used has the name of its file, `{}`",
                read.models[0], stmt.name
            ));
        }
        if let Some(twice) = read.models.iter().find(|m| known.contains(m)) {
            return Err(format!("{path} uses two models called `{twice}`"));
        }
        known.extend(read.models);
        waiting.extend(read.uses.into_iter().map(|u| (u, folder.clone())));
        let _ = write!(out, "\n# {} is from {from}\n{text}", stmt.name);
        used.push(format!("{} ({from})", stmt.name));
    }
    Ok((out, used))
}

fn law(name: &str) -> Option<&'static str> {
    let id = name.replace('_', "-");
    let laws = catalogue().1;
    laws.into_iter().find(|l| l.id == id).map(|l| l.model)
}

/// The file, if it lies in the folder of the first model or below. A path that leads out of it, also by a link, does not.
fn inside(file: &str, folder: &Path, beside: Option<&Path>) -> Result<PathBuf, String> {
    let written = Path::new(file);
    let plain = |c: Component<'_>| matches!(c, Component::Normal(_) | Component::CurDir);
    if file.contains('\\') || !written.components().all(plain) {
        return Err(format!(
            "`use \"{file}\"` has to be a path below the folder of the model, with `/` in it"
        ));
    }
    let at = folder.join(written);
    let real = at
        .canonicalize()
        .map_err(|e| format!("cannot read {}: {e}", at.display()))?;
    let root = beside.unwrap_or(folder);
    let root = root
        .canonicalize()
        .map_err(|e| format!("cannot read {}: {e}", root.display()))?;
    if !real.starts_with(&root) {
        return Err(format!(
            "`use \"{file}\"` leads out of the folder of the model"
        ));
    }
    Ok(real)
}
