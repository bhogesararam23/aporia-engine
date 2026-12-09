//! The investigation directory: a journal, the artefact files, and a manifest written last.
//!
//! The layout is the contract a reader can rely on: if `manifest.json` is present, the journal is
//! expected to be complete and the manifest's head and sandbox digest are expected to match the
//! bytes on disk. `verify_record` checks exactly that, and `aporia investigate report` refuses a
//! record that fails.

use crate::journal::{Journal, RecordError, now_seconds, verify_journal};
use crate::json;
use crate::session::SessionState;
use aporia_store::Json;
use aporia_store::digest::sha256_hex;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// A new investigation directory on disk.
#[derive(Debug)]
pub struct RecordDir {
    root: PathBuf,
    workspace: PathBuf,
    journal: Journal,
}

impl RecordDir {
    /// Create a new directory under `workdir`. The name carries the Unix second, with a numeric
    /// suffix if two investigations start in the same second; an existing directory is never reused.
    pub fn create(workdir: &Path) -> Result<Self, RecordError> {
        fs::create_dir_all(workdir).map_err(|source| RecordError::Io {
            path: workdir.to_path_buf(),
            action: "create the work directory",
            source,
        })?;
        let base = format!("inv-{}", now_seconds());
        let mut candidate = workdir.join(&base);
        let mut suffix = 1u32;
        loop {
            match fs::create_dir(&candidate) {
                Ok(()) => break,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    candidate = workdir.join(format!("{base}-{suffix}"));
                    suffix += 1;
                    if suffix > 10_000 {
                        return Err(RecordError::Io {
                            path: candidate,
                            action: "find a free investigation name",
                            source: error,
                        });
                    }
                }
                Err(source) => {
                    return Err(RecordError::Io {
                        path: candidate,
                        action: "create the investigation directory",
                        source,
                    });
                }
            }
        }
        let root = candidate.canonicalize().map_err(|source| RecordError::Io {
            path: candidate.clone(),
            action: "resolve the investigation directory",
            source,
        })?;
        let journal = Journal::create(&root.join("journal.jsonl"))?;
        let workspace = root.join("workspace");
        Ok(Self {
            root,
            workspace,
            journal,
        })
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Reopen an existing investigation directory. The journal's chain is verified before it is
    /// opened for appending; the workspace is the copy the previous process left behind.
    pub fn open(root: &Path) -> Result<Self, RecordError> {
        let root = root.canonicalize().map_err(|source| RecordError::Io {
            path: root.to_path_buf(),
            action: "resolve the investigation directory",
            source,
        })?;
        let journal = Journal::open(&root.join("journal.jsonl"))?;
        let workspace = root.join("workspace");
        Ok(Self {
            root,
            workspace,
            journal,
        })
    }

    #[must_use]
    pub fn workspace(&self) -> &Path {
        &self.workspace
    }

    pub fn journal_mut(&mut self) -> &mut Journal {
        &mut self.journal
    }

    #[must_use]
    pub fn journal(&self) -> &Journal {
        &self.journal
    }

    /// Write a JSON artefact. Names are simple: no separators, no traversal.
    pub fn write_json(&self, name: &str, value: &Json) -> Result<(), RecordError> {
        self.write_text(name, &value.to_pretty())
    }

    /// Write a text artefact.
    pub fn write_text(&self, name: &str, text: &str) -> Result<(), RecordError> {
        write_text_at(&self.root, name, text)
    }

    /// Write `manifest.json` last. Its presence is what makes a record complete.
    pub fn finish(&self, manifest: &Json) -> Result<(), RecordError> {
        self.write_json("manifest.json", manifest)
    }

    /// Refresh an existing manifest's journal head and event count after an authorised append
    /// (an export, say). A record without a manifest is still open; there is nothing to refresh.
    pub fn refresh_manifest(&mut self) -> Result<(), RecordError> {
        let path = self.root.join("manifest.json");
        if !path.is_file() {
            return Ok(());
        }
        let text = fs::read_to_string(&path).map_err(|source| RecordError::Io {
            path: path.clone(),
            action: "read the manifest",
            source,
        })?;
        let mut value = Json::parse(&text).map_err(|error| RecordError::Manifest {
            path: path.clone(),
            reason: error.to_string(),
        })?;
        if let Json::Obj(fields) = &mut value {
            for (name, field) in fields.iter_mut() {
                if name == "journal" {
                    *field = Json::object(vec![
                        ("events", Json::count(self.journal.events())),
                        ("head", Json::text(self.journal.head())),
                    ]);
                }
            }
        }
        self.write_json("manifest.json", &value)
    }

    /// Write the session checkpoint atomically: a temporary file is synced, then renamed over
    /// the old one. A process that dies mid-write leaves either the previous checkpoint or a
    /// stray temporary file -- never a half-written `session.json`. The journal remains
    /// authoritative; this file is a derived summary for `list` and `status`.
    pub fn write_checkpoint(&self, state: &SessionState) -> Result<(), RecordError> {
        let temporary = self.root.join("session.json.tmp");
        let final_path = self.root.join("session.json");
        let text = state.to_json().to_pretty();
        let mut file = fs::File::create(&temporary).map_err(|source| RecordError::Io {
            path: temporary.clone(),
            action: "create the checkpoint temporary file",
            source,
        })?;
        file.write_all(text.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|source| RecordError::Io {
                path: temporary.clone(),
                action: "write the checkpoint",
                source,
            })?;
        drop(file);
        fs::rename(&temporary, &final_path).map_err(|source| RecordError::Io {
            path: final_path,
            action: "replace the checkpoint",
            source,
        })
    }

    /// Read this record's checkpoint, if it has one.
    pub fn read_checkpoint(&self) -> Result<Option<SessionState>, RecordError> {
        read_checkpoint(&self.root)
    }
}

/// Validate an artefact name and resolve it under `root`: one simple file name, no traversal.
fn artefact_path(root: &Path, name: &str) -> Result<PathBuf, RecordError> {
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        return Err(RecordError::Io {
            path: root.join(name),
            action: "use an artefact name",
            source: std::io::Error::other("the name must be one simple file name"),
        });
    }
    Ok(root.join(name))
}

/// Write a text artefact into the record at `root`, synced before the call returns.
pub fn write_text_at(root: &Path, name: &str, text: &str) -> Result<(), RecordError> {
    let path = artefact_path(root, name)?;
    let mut file = fs::File::create(&path).map_err(|source| RecordError::Io {
        path: path.clone(),
        action: "create an artefact",
        source,
    })?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|source| RecordError::Io {
            path,
            action: "write an artefact",
            source,
        })
}

/// What `verify_record` learned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordSummary {
    pub outcome: String,
    pub provider: String,
    pub events: u64,
    pub head: String,
    /// The derived files whose digests the manifest records and that matched. A derived file that is
    /// not listed here (a record written before the manifest carried them) is *not* verified, and a
    /// reader must be told so rather than shown it under a "verified" heading.
    pub verified_files: Vec<&'static str>,
}

/// The derived files a finished investigation's manifest carries digests for, with the manifest key.
///
/// `sandbox.json` (every copied file with its digest, the baseline "the original was not changed" and
/// the export diff rest on) and `inspection.json` (the facts `F1`, `F2`… that plans and findings
/// cite) are listed here although neither is derived from the journal: they are written once, before
/// the first turn, and the manifest is the only thing that can say they were not altered afterwards.
/// They sit in the manifest's `derived` object so that a record written before they were covered
/// still verifies as it always did, and says so (see [`RecordSummary::verified_files`]).
pub const DERIVED_FILES: [(&str, &str); 4] = [
    ("report.md", "report_sha256"),
    ("investigation.json", "summary_sha256"),
    ("sandbox.json", "sandbox_sha256"),
    ("inspection.json", "inspection_sha256"),
];

/// The `derived` manifest object for the files in `root`: each present file's digest under its key.
#[must_use]
pub fn derived_digests(root: &Path) -> Json {
    Json::Obj(
        DERIVED_FILES
            .iter()
            .filter_map(|(file, key)| {
                fs::read(root.join(file))
                    .ok()
                    .map(|bytes| ((*key).to_string(), Json::text(sha256_hex(&bytes))))
            })
            .collect(),
    )
}

/// Read a record directory's checkpoint without opening its journal. A directory with no
/// checkpoint is a first-slice record or one that died before its first checkpoint: `None`, not
/// an error. A checkpoint that exists but cannot be parsed is a named refusal -- a reader must
/// not silently treat a corrupt summary as an empty session.
pub fn read_checkpoint(root: &Path) -> Result<Option<SessionState>, RecordError> {
    let path = root.join("session.json");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(RecordError::Io {
                path,
                action: "read the session checkpoint",
                source,
            });
        }
    };
    let value = Json::parse(&text).map_err(|error| RecordError::Checkpoint {
        path: path.clone(),
        reason: error.to_string(),
    })?;
    SessionState::from_json(&value)
        .map(Some)
        .map_err(|reason| RecordError::Checkpoint { path, reason })
}

/// Verify a finished investigation: the journal chain, the manifest's head and event count, the
/// digest of `sandbox.json` and of each derived file (`report.md`, `investigation.json`) when the
/// manifest records one.
pub fn verify_record(root: &Path) -> Result<RecordSummary, RecordError> {
    let manifest_path = root.join("manifest.json");
    if !manifest_path.is_file() {
        return Err(RecordError::NotFinalised(root.to_path_buf()));
    }
    let text = fs::read_to_string(&manifest_path).map_err(|source| RecordError::Io {
        path: manifest_path.clone(),
        action: "read the manifest",
        source,
    })?;
    let value = Json::parse(&text).map_err(|error| RecordError::Manifest {
        path: manifest_path.clone(),
        reason: error.to_string(),
    })?;
    let fields = json::fields(&value).ok_or_else(|| RecordError::Manifest {
        path: manifest_path.clone(),
        reason: "the manifest must be an object".to_string(),
    })?;
    let journal_object = json::field(fields, "journal")
        .and_then(json::fields)
        .ok_or_else(|| RecordError::Manifest {
            path: manifest_path.clone(),
            reason: "missing journal object".to_string(),
        })?;
    let expected_head = json::string(journal_object, "head")
        .map_err(|reason| RecordError::Manifest {
            path: manifest_path.clone(),
            reason,
        })?
        .to_string();
    let expected_events =
        json::u64_value(journal_object, "events").map_err(|reason| RecordError::Manifest {
            path: manifest_path.clone(),
            reason,
        })?;

    let verified = verify_journal(&root.join("journal.jsonl"))?;
    if verified.head != expected_head {
        return Err(RecordError::Head {
            expected: expected_head,
            found: verified.head,
        });
    }
    if verified.events != expected_events {
        return Err(RecordError::Events {
            expected: expected_events,
            found: verified.events,
        });
    }

    if let Some(expected) = json::field(fields, "sandbox_sha256").and_then(Json::as_str) {
        let sandbox_path = root.join("sandbox.json");
        let bytes = fs::read(&sandbox_path).map_err(|source| RecordError::Io {
            path: sandbox_path,
            action: "read the sandbox record",
            source,
        })?;
        let found = sha256_hex(&bytes);
        if found != expected {
            return Err(RecordError::SandboxDigest {
                expected: expected.to_string(),
                found,
            });
        }
    }

    let mut verified_files = Vec::new();
    if let Some(derived) = json::field(fields, "derived").and_then(json::fields) {
        for (file, key) in DERIVED_FILES {
            let Some(expected) = json::field(derived, key).and_then(Json::as_str) else {
                continue;
            };
            let path = root.join(file);
            let bytes = fs::read(&path).map_err(|source| RecordError::Io {
                path,
                action: "read a derived file",
                source,
            })?;
            let found = sha256_hex(&bytes);
            if found != expected {
                return Err(RecordError::Derived {
                    file,
                    expected: expected.to_string(),
                    found,
                });
            }
            verified_files.push(file);
        }
    }

    Ok(RecordSummary {
        outcome: json::field(fields, "outcome")
            .and_then(Json::as_str)
            .unwrap_or("unknown")
            .to_string(),
        provider: json::field(fields, "provider")
            .and_then(Json::as_str)
            .unwrap_or("unknown")
            .to_string(),
        events: verified.events,
        head: verified.head,
        verified_files,
    })
}

/// Where a file the journal recorded an edit to stands in the workspace now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditState {
    /// The file has the digest the last recorded edit left it with (or is absent after a recorded
    /// deletion).
    Matches,
    /// The file differs from the last recorded edit. A command the agent ran may have rewritten it
    /// since (commands are recorded, their effects on files are not), or the workspace was changed
    /// afterwards; the record cannot tell which.
    Differs,
    /// The file the last recorded edit left in place is gone.
    Missing,
}

/// One path an edit tool changed, and what the workspace holds for it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditCheck {
    pub path: String,
    pub state: EditState,
}

/// Compare the workspace with the last edit the journal recorded for each path.
///
/// This is a cross-check, not a proof: only the edit tools record digests, so a path can differ
/// legitimately after a command wrote to it, and a file no edit tool touched is not covered at all.
/// What it does catch is the plain case: a recorded edit whose file is not what the journal says
/// it left.
///
/// # Errors
/// The journal cannot be read or has a malformed event.
pub fn check_recorded_edits(root: &Path) -> Result<Vec<EditCheck>, RecordError> {
    let journal_path = root.join("journal.jsonl");
    let text = fs::read_to_string(&journal_path).map_err(|source| RecordError::Io {
        path: journal_path.clone(),
        action: "read the journal",
        source,
    })?;
    // The last recorded digest per path, in the order the paths first appear.
    let mut order: Vec<String> = Vec::new();
    let mut last: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    for (index, line) in text.lines().enumerate() {
        let event = Json::parse(line).map_err(|error| RecordError::Json {
            path: journal_path.clone(),
            line: index,
            reason: error.to_string(),
        })?;
        let Some(fields) = json::fields(&event) else {
            continue;
        };
        if json::field(fields, "kind").and_then(Json::as_str) != Some("change.applied") {
            continue;
        }
        let change = json::field(fields, "payload")
            .ok_or_else(|| "change.applied has no payload".to_string())
            .and_then(crate::investigation::FileChange::from_json)
            .map_err(|reason| RecordError::Json {
                path: journal_path.clone(),
                line: index,
                reason,
            })?;
        if !last.contains_key(&change.path) {
            order.push(change.path.clone());
        }
        last.insert(change.path, change.after);
    }
    let workspace = root.join("workspace");
    Ok(order
        .into_iter()
        .map(|path| {
            let expected = last.remove(&path).flatten();
            let state = edit_state(&workspace, &path, expected.as_deref());
            EditCheck { path, state }
        })
        .collect())
}

fn edit_state(workspace: &Path, path: &str, expected: Option<&str>) -> EditState {
    let relative = Path::new(path);
    // A recorded path is relative to the workspace. Anything else cannot be what an edit tool wrote.
    if !relative
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)))
    {
        return EditState::Differs;
    }
    let full = workspace.join(relative);
    let Ok(metadata) = fs::symlink_metadata(&full) else {
        return if expected.is_none() {
            EditState::Matches
        } else {
            EditState::Missing
        };
    };
    if !metadata.is_file() {
        return EditState::Differs;
    }
    match (expected, fs::read(&full)) {
        (Some(digest), Ok(bytes)) if sha256_hex(&bytes) == digest => EditState::Matches,
        _ => EditState::Differs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{Phase, SESSION_SCHEMA, SessionStatus};
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Workdir(PathBuf);

    impl Workdir {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "aporia-record-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("workdir");
            Self(path)
        }
    }

    impl Drop for Workdir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn state(turns: u64) -> SessionState {
        SessionState {
            schema: SESSION_SCHEMA,
            id: "inv-test".to_string(),
            phase: Phase::Working,
            status: SessionStatus::Active,
            objective: "test the checkpoint".to_string(),
            source: "nowhere".to_string(),
            provider: "scripted".to_string(),
            started: "2026-11-10T00:00:00Z".to_string(),
            updated: "2026-11-10T00:00:01Z".to_string(),
            turns,
            calls: turns * 2,
            plan_version: 1,
            approved_version: 1,
        }
    }

    #[test]
    fn a_checkpoint_round_trips_and_a_second_write_replaces_it() {
        let workdir = Workdir::new();
        let record = RecordDir::create(&workdir.0).expect("record");
        assert_eq!(record.read_checkpoint().expect("read"), None);
        record.write_checkpoint(&state(1)).expect("write");
        assert_eq!(record.read_checkpoint().expect("read"), Some(state(1)));
        record.write_checkpoint(&state(5)).expect("replace");
        assert_eq!(record.read_checkpoint().expect("read"), Some(state(5)));
        assert!(
            !record.root().join("session.json.tmp").exists(),
            "the temporary file must not survive a successful write"
        );
    }

    #[test]
    fn a_stray_temporary_file_is_not_a_checkpoint() {
        let workdir = Workdir::new();
        let record = RecordDir::create(&workdir.0).expect("record");
        fs::write(record.root().join("session.json.tmp"), b"{\"half\":").expect("stray");
        assert_eq!(record.read_checkpoint().expect("read"), None);
    }

    #[test]
    fn a_corrupt_checkpoint_is_a_named_refusal_not_an_empty_session() {
        let workdir = Workdir::new();
        let record = RecordDir::create(&workdir.0).expect("record");
        fs::write(record.root().join("session.json"), b"not json").expect("corrupt");
        let error = record.read_checkpoint().expect_err("corrupt checkpoint");
        assert!(matches!(error, RecordError::Checkpoint { .. }), "{error:?}");
    }

    #[test]
    fn a_checkpoint_of_a_future_schema_is_refused_by_version() {
        let workdir = Workdir::new();
        let record = RecordDir::create(&workdir.0).expect("record");
        let mut value = state(1).to_json();
        if let Json::Obj(fields) = &mut value {
            for (name, field) in fields.iter_mut() {
                if name == "schema" {
                    *field = Json::count(SESSION_SCHEMA + 1);
                }
            }
        }
        fs::write(record.root().join("session.json"), value.to_pretty()).expect("write");
        let error = record.read_checkpoint().expect_err("future schema");
        assert!(error.to_string().contains("schema"), "{error}");
    }

    fn record_edit(record: &mut RecordDir, path: &str, kind: &str, after: Option<&str>) {
        let change = crate::investigation::FileChange {
            path: path.to_string(),
            kind: crate::investigation::ChangeKind::parse(kind).expect("kind"),
            before: None,
            after: after.map(str::to_string),
        };
        record
            .journal_mut()
            .append("change.applied", change.to_json())
            .expect("append");
    }

    #[test]
    fn recorded_edits_are_compared_with_the_workspace() {
        let workdir = Workdir::new();
        let mut record = RecordDir::create(&workdir.0).expect("record");
        let workspace = record.workspace().to_path_buf();
        fs::create_dir_all(workspace.join("src")).expect("dirs");
        fs::write(workspace.join("src/kept.py"), b"kept\n").expect("kept");
        fs::write(workspace.join("src/changed.py"), b"edited later\n").expect("changed");
        fs::write(workspace.join("src/replaced.py"), b"final\n").expect("replaced");
        record_edit(
            &mut record,
            "src/kept.py",
            "created",
            Some(&sha256_hex(b"kept\n")),
        );
        record_edit(
            &mut record,
            "src/changed.py",
            "created",
            Some(&sha256_hex(b"as written\n")),
        );
        record_edit(
            &mut record,
            "src/gone.py",
            "created",
            Some(&sha256_hex(b"x")),
        );
        record_edit(&mut record, "src/deleted.py", "deleted", None);
        // Two edits to one path: the last one is the one the file must match.
        record_edit(
            &mut record,
            "src/replaced.py",
            "created",
            Some(&sha256_hex(b"first\n")),
        );
        record_edit(
            &mut record,
            "src/replaced.py",
            "modified",
            Some(&sha256_hex(b"final\n")),
        );
        record_edit(
            &mut record,
            "../escape.py",
            "created",
            Some(&sha256_hex(b"x")),
        );

        let checks = check_recorded_edits(record.root()).expect("check");
        let state = |name: &str| {
            checks
                .iter()
                .find(|check| check.path == name)
                .unwrap_or_else(|| panic!("{name} missing from {checks:?}"))
                .state
        };
        assert_eq!(state("src/kept.py"), EditState::Matches);
        assert_eq!(state("src/changed.py"), EditState::Differs);
        assert_eq!(state("src/gone.py"), EditState::Missing);
        assert_eq!(state("src/deleted.py"), EditState::Matches);
        assert_eq!(state("src/replaced.py"), EditState::Matches);
        assert_eq!(state("../escape.py"), EditState::Differs);
        assert_eq!(checks.len(), 6, "one entry per path: {checks:?}");
    }
}
