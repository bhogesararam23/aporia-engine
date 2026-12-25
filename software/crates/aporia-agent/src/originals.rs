//! The project's files as they were when the investigation copied them.
//!
//! A change is shown, exported and reverted against the original. The project itself is not that: the
//! person goes on working in it, and a record can be read where the project is not. So the first tool call
//! that is about to change a file keeps its original in the record, under `originals/`, named by its
//! digest. `sandbox.json` says which digest belongs to which path, and only bytes with that digest are
//! accepted, wherever they are found.

use crate::json;
use aporia_store::Json;
use aporia_store::digest::sha256_hex;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The directory of a record that holds them.
pub const DIRECTORY: &str = "originals";

/// Where the original of a path is looked up.
#[derive(Clone, Debug)]
pub struct Originals {
    source: PathBuf,
    /// The record and the digest of every file it copied; `None` for a workspace that has no record.
    recorded: Option<(PathBuf, BTreeMap<String, String>)>,
}

impl Originals {
    /// The originals of the project at `source`, taken as it is: for a workspace without a record.
    #[must_use]
    pub fn of_project(source: &Path) -> Self {
        Self {
            source: source.to_path_buf(),
            recorded: None,
        }
    }

    /// The originals of the record at `root`, whose project was at `source`.
    ///
    /// # Errors
    /// The list of copied files is missing or cannot be read.
    pub fn of_record(root: &Path, source: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(root.join("sandbox.json"))
            .map_err(|error| format!("sandbox.json: {error}"))?;
        let list = Json::parse(&text).map_err(|error| format!("sandbox.json: {error}"))?;
        let fields = json::fields(&list).ok_or("sandbox.json is not an object")?;
        let mut digests = BTreeMap::new();
        for file in json::array(fields, "files")? {
            let file = json::fields(file).ok_or("sandbox.json: a file is not an object")?;
            digests.insert(
                json::string(file, "path")?.to_string(),
                json::string(file, "sha256")?.to_string(),
            );
        }
        Ok(Self {
            source: source.to_path_buf(),
            recorded: Some((root.to_path_buf(), digests)),
        })
    }

    /// The originals for the workspace of a session: those of the record around it, if it has one.
    ///
    /// # Errors
    /// As [`Self::of_record`].
    pub fn of_workspace(workspace: &Path, source: &Path) -> Result<Self, String> {
        match workspace.parent() {
            Some(root) if root.join("sandbox.json").is_file() => Self::of_record(root, source),
            _ => Ok(Self::of_project(source)),
        }
    }

    /// The digest of every file that was copied, or `None` for a workspace that has no record.
    #[must_use]
    pub fn copied(&self) -> Option<&BTreeMap<String, String>> {
        self.recorded.as_ref().map(|(_, digests)| digests)
    }

    /// The bytes `path` had, or `None` when the project had no such file.
    ///
    /// # Errors
    /// Neither the record nor the project has the bytes the investigation copied.
    pub fn read(&self, path: &str) -> Result<Option<Vec<u8>>, String> {
        let Some((root, digests)) = &self.recorded else {
            return match std::fs::read(self.source.join(path)) {
                Ok(bytes) => Ok(Some(bytes)),
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
                Err(error) => Err(format!("cannot read `{path}`: {error}")),
            };
        };
        let Some(digest) = digests.get(path) else {
            return Ok(None);
        };
        [root.join(DIRECTORY).join(digest), self.source.join(path)]
            .iter()
            .find_map(|place| with_digest(place, digest))
            .map(Some)
            .ok_or_else(|| {
                format!(
                    "the original of `{path}` is not available: this record does not hold it, and {} is not \
                     the file that was copied",
                    self.source.join(path).display()
                )
            })
    }

    /// Keep the original of `path` in the record. Called before the workspace's file is changed, which
    /// is then still a second place to find it. Does nothing for a file the project did not have.
    ///
    /// # Errors
    /// The original cannot be found or cannot be written.
    pub fn keep(&self, path: &str, workspace: &Path) -> Result<(), String> {
        let Some((root, digests)) = &self.recorded else {
            return Ok(());
        };
        let Some(digest) = digests.get(path) else {
            return Ok(());
        };
        let kept = root.join(DIRECTORY).join(digest);
        if with_digest(&kept, digest).is_some() {
            return Ok(());
        }
        // A program may have changed the workspace's file already; the project's is then the original.
        let Some(bytes) = with_digest(&workspace.join(path), digest)
            .or_else(|| with_digest(&self.source.join(path), digest))
        else {
            // Not a reason to refuse the change: `read` says what is missing if it is ever needed.
            return Ok(());
        };
        std::fs::create_dir_all(root.join(DIRECTORY))
            .and_then(|()| std::fs::write(&kept, bytes))
            .map_err(|error| format!("cannot keep the original of `{path}`: {error}"))
    }

    /// Whether the project is there and its `path` is no longer what was copied: a patch against the
    /// original may then not apply.
    #[must_use]
    pub fn changed_since(&self, path: &str) -> bool {
        let Some((_, digests)) = &self.recorded else {
            return false;
        };
        let now = std::fs::read(self.source.join(path))
            .ok()
            .map(|bytes| sha256_hex(&bytes));
        self.source.is_dir() && now.as_ref() != digests.get(path)
    }
}

/// The bytes at `place`, if they are the ones `digest` names.
fn with_digest(place: &Path, digest: &str) -> Option<Vec<u8>> {
    std::fs::read(place)
        .ok()
        .filter(|bytes| sha256_hex(bytes) == digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base =
            std::env::temp_dir().join(format!("aporia-originals-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (source, root) = (base.join("source"), base.join("record"));
        std::fs::create_dir_all(&source).expect("source");
        std::fs::create_dir_all(root.join("workspace")).expect("workspace");
        std::fs::write(source.join("a.txt"), b"one\n").expect("file");
        std::fs::write(root.join("workspace/a.txt"), b"one\n").expect("copy");
        std::fs::write(
            root.join("sandbox.json"),
            format!(
                r#"{{"files":[{{"path":"a.txt","bytes":4,"sha256":"{}"}}]}}"#,
                sha256_hex(b"one\n")
            ),
        )
        .expect("list");
        (base, source, root)
    }

    #[test]
    fn the_original_survives_changes_on_both_sides() {
        let (base, source, root) = record("both");
        let workspace = root.join("workspace");
        // A program rewrote the copy before any tool did; the project's file is still the original.
        std::fs::write(workspace.join("a.txt"), b"by a program\n").expect("write");
        let originals = Originals::of_workspace(&workspace, &source).expect("originals");
        originals.keep("a.txt", &workspace).expect("keep");
        std::fs::write(source.join("a.txt"), b"by the person\n").expect("write");
        assert_eq!(originals.read("a.txt"), Ok(Some(b"one\n".to_vec())));
        assert!(originals.changed_since("a.txt"));
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn a_file_the_project_did_not_have_has_no_original_even_if_it_has_one_now() {
        let (base, source, root) = record("new");
        std::fs::write(source.join("b.txt"), b"added later\n").expect("write");
        let originals = Originals::of_record(&root, &source).expect("originals");
        assert_eq!(originals.read("b.txt"), Ok(None));
        assert!(originals.changed_since("b.txt"));
        std::fs::remove_dir_all(&source).expect("remove");
        assert!(
            !originals.changed_since("a.txt"),
            "no project, nothing to compare"
        );
        assert!(originals.read("a.txt").is_err());
        let _ = std::fs::remove_dir_all(base);
    }
}
