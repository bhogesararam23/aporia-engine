//! Naming a record: a directory, an id `aporia agent list` prints, or `latest`.

use crate::flags::DEFAULT_WORKDIR;
use std::path::{Path, PathBuf};

/// The record `name` stands for. A directory that exists is what it says; otherwise the name is looked
/// up in the work directory.
///
/// # Errors
/// One sentence saying what was looked for and where.
pub fn find(name: &str, workdir: &Path) -> Result<PathBuf, String> {
    let path = PathBuf::from(name);
    if path.is_dir() {
        return Ok(path);
    }
    if name == "latest" {
        return all(workdir)
            .map_err(|error| format!("cannot read {}: {error}", workdir.display()))?
            .pop()
            .ok_or_else(|| format!("there are no investigations in {}", workdir.display()));
    }
    let inside = workdir.join(name);
    if !name.contains(['/', '\\']) && !name.is_empty() && name != ".." && inside.is_dir() {
        return Ok(inside);
    }
    Err(format!(
        "there is no investigation `{name}`: it is neither a directory nor an id in {} (`aporia agent list` shows them, and `latest` is the newest)",
        workdir.display()
    ))
}

/// Keep the default work directory out of the project's version control: records hold whole copies of the
/// project. Only `.aporia/` itself is touched, and a `.gitignore` already there is left alone. Failing to
/// write it is no reason to stop.
pub fn hide_from_git(workdir: &Path) {
    let default = Path::new(DEFAULT_WORKDIR);
    if workdir != default {
        return;
    }
    if let Some(parent) = default.parent()
        && std::fs::create_dir_all(parent).is_ok()
        && !parent.join(".gitignore").exists()
    {
        let _ = std::fs::write(parent.join(".gitignore"), "*\n");
    }
}

/// The records of a work directory, oldest first: an id carries the second it started.
///
/// # Errors
/// The directory cannot be read.
pub fn all(workdir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut records: Vec<PathBuf> = std::fs::read_dir(workdir)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    records.sort();
    Ok(records)
}

/// How to write `record` in a command: its id when it is in the default work directory of the current
/// directory, else its path, quoted when it holds a space.
#[must_use]
pub fn name_of(record: &Path) -> String {
    let default = Path::new(DEFAULT_WORKDIR);
    if let (Some(name), Some(parent)) = (record.file_name(), record.parent())
        && (parent == default
            || matches!((parent.canonicalize(), default.canonicalize()), (Ok(a), Ok(b)) if a == b))
    {
        return name.to_string_lossy().into_owned();
    }
    let shown = record.display().to_string();
    let shown = shown.strip_prefix(r"\\?\").unwrap_or(&shown);
    if shown.contains(char::is_whitespace) {
        format!("\"{shown}\"")
    } else {
        shown.to_string()
    }
}

/// The command that continues `record`, ready to copy when the environment names the provider.
#[must_use]
pub fn resume_command(record: &Path) -> String {
    let provider = if std::env::var_os(crate::flags::PROVIDER_VARIABLE).is_some() {
        ""
    } else {
        " --provider PROVIDER"
    };
    format!("aporia agent resume {}{provider}", name_of(record))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_found_by_path_by_id_and_as_the_latest() {
        let root = std::env::temp_dir().join(format!("aporia-records-{}", std::process::id()));
        for id in ["inv-1798000001", "inv-1798000002"] {
            std::fs::create_dir_all(root.join(id)).unwrap();
        }
        let first = root.join("inv-1798000001");
        assert_eq!(find("inv-1798000001", &root).unwrap(), first);
        assert_eq!(find(&first.display().to_string(), &root).unwrap(), first);
        assert_eq!(find("latest", &root).unwrap(), root.join("inv-1798000002"));
        for missing in ["inv-3", "", "../x"] {
            assert!(find(missing, &root).is_err(), "{missing:?} was found");
        }
        assert!(name_of(&first).contains("inv-1798000001"));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
