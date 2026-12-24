//! Exporting the workspace changeset to a user-controlled location, only with authorisation.
//!
//! The tool prepares the patch inside the investigation record and asks; it never writes to the
//! destination itself. The engine performs the write only after a recorded `ChangesetExport`
//! approval, and the journal carries the destination and the patch's digest. A refusal leaves
//! the patch in the record and the investigation alive. The original project is never a valid
//! destination: export is how a person takes the change home, not how the agent writes the source.

use super::result::{ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::diff::{Changeset, DiffError, changeset};
use crate::json;
use crate::originals::Originals;
use crate::scope::{ApprovalKind, ApprovalRequest, Risk};
use aporia_store::Json;
use aporia_store::digest::sha256_hex;
use std::path::{Component, Path, PathBuf};

const OUTPUT_LIMIT: usize = 16 * 1024;

/// Register the export tool.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(ExportChangeset::new()))
}

/// Where the prepared patch lives inside the record, before and after any decision.
pub const PATCH_ARTEFACT: &str = "changeset.patch";

/// What a record's workspace changed, and what a person should know before using it.
#[derive(Debug)]
pub struct RecordedChanges {
    pub set: Changeset,
    /// The project the record was opened against.
    pub source: PathBuf,
    /// What the host saw run after the last change.
    pub check: String,
    /// The changed files that are no longer, in the project, what the investigation copied.
    pub changed_since: Vec<String>,
}

/// Why a record's changes cannot be shown.
#[derive(Debug)]
pub enum ChangesError {
    /// The record is not the one that was written, or cannot be read.
    Record(String),
    /// The record is intact, and a file it changed or its original cannot be read.
    Files(DiffError),
}

impl std::fmt::Display for ChangesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Record(reason) => write!(f, "{reason}"),
            Self::Files(error) => write!(f, "{error}"),
        }
    }
}

impl From<String> for ChangesError {
    fn from(reason: String) -> Self {
        Self::Record(reason)
    }
}

/// The changeset a record's workspace holds against the files it was copied from, read from the journal
/// alone. The chain is verified first: an export never stands on bytes that are not the ones written.
///
/// # Errors
/// See [`ChangesError`].
pub fn changeset_from_record(root: &Path) -> Result<RecordedChanges, ChangesError> {
    let journal_path = root.join("journal.jsonl");
    crate::journal::verify_journal(&journal_path).map_err(|error| error.to_string())?;
    let text = std::fs::read_to_string(&journal_path).map_err(|error| error.to_string())?;
    let mut source: Option<PathBuf> = None;
    let mut paths: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let value = Json::parse(line).map_err(|error| error.to_string())?;
        let fields = json::fields(&value).ok_or_else(|| "a journal line".to_string())?;
        let kind = json::string(fields, "kind")?;
        let payload = json::required(fields, "payload")?;
        match kind {
            "session.started" => {
                let pfields = json::fields(payload).ok_or_else(|| "session.started".to_string())?;
                source = Some(PathBuf::from(json::string(pfields, "source")?));
            }
            "change.applied" => {
                let change = crate::investigation::FileChange::from_json(payload)?;
                paths.push(change.path);
            }
            _ => {}
        }
    }
    let source = source.ok_or_else(|| "the record has no session.started event".to_string())?;
    let workspace = root.join("workspace");
    let originals = Originals::of_record(root, &source)?;
    let set = changeset(&originals, &workspace, &paths).map_err(ChangesError::Files)?;
    let check = crate::check::verdict_of_record(&text, &workspace)?;
    let changed_since = set
        .files
        .iter()
        .filter(|path| originals.changed_since(path))
        .cloned()
        .collect();
    Ok(RecordedChanges {
        set,
        source,
        check,
        changed_since,
    })
}

struct ExportChangeset {
    meta: ToolMeta,
}

impl ExportChangeset {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "export_changeset",
                "Prepare the workspace's net changes as a unified diff and ask permission to write it to a destination outside the sandbox. The write happens only after the person approves; the original project is never a valid destination.",
                r#"{"type":"object","properties":{"destination":{"type":"string","minLength":1,"description":"file path to write the patch to, outside the source project and the workspace"}},"required":["destination"],"additionalProperties":false}"#,
                Risk::WorkspaceWrite,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for ExportChangeset {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let destination = json::string(fields, "destination")?;
        let resolved = validate_destination(destination, context)?;
        let workspace = context.sandbox().root().to_path_buf();
        let originals = Originals::of_workspace(&workspace, context.source())
            .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))?;

        let session = context.session_mut().ok_or_else(|| {
            ToolFailure::new(
                ErrorClass::Internal,
                "export_changeset needs an investigation session",
            )
        })?;
        let paths: Vec<String> = session
            .investigation()
            .changes
            .iter()
            .map(|change| change.path.clone())
            .collect();
        if paths.is_empty() {
            return Err(ToolFailure::new(
                ErrorClass::NotFound,
                "no changes have been recorded in this workspace; there is nothing to export",
            ));
        }
        let set = changeset(&originals, &workspace, &paths)
            .map_err(|error| ToolFailure::new(ErrorClass::Io, error.to_string()))?;
        if set.is_empty() {
            return Err(ToolFailure::new(
                ErrorClass::NotFound,
                "every recorded change was reverted; the workspace matches the original",
            ));
        }
        let digest = sha256_hex(set.patch.as_bytes());
        session
            .write_record_text(PATCH_ARTEFACT, &set.patch)
            .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))?;
        let check = session.investigation().verdict(&workspace);
        session.request_approval(ApprovalRequest {
            kind: ApprovalKind::ChangesetExport,
            title: format!(
                "export {} changed file(s) to {}?",
                set.files.len(),
                resolved.display()
            ),
            detail: Json::object(vec![
                ("destination", Json::text(resolved.display().to_string())),
                ("files", Json::count(set.files.len() as u64)),
                ("sha256", Json::text(&digest)),
                ("change_check", Json::text(check)),
                (
                    "binary",
                    Json::Arr(set.binary.iter().map(Json::text).collect()),
                ),
            ]),
        });
        let mut text = format!(
            "changeset prepared: {} file(s), sha256 {digest}; it is in the record as {PATCH_ARTEFACT} and waits for approval to write to {}",
            set.files.len(),
            resolved.display()
        );
        if !set.binary.is_empty() {
            use std::fmt::Write as _;
            let _ = writeln!(
                text,
                "not representable as text and NOT in the patch: {}",
                set.binary.join(", ")
            );
        }
        Ok(ToolOutput::text(text))
    }
}

/// What is at an export destination right now. The leaf is looked at without following a link: a
/// destination that is a symbolic link would otherwise send the write wherever the link points,
/// including into the source project the export is forbidden to touch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestinationState {
    /// Nothing is there; the export creates the file.
    Missing,
    /// A regular file is there; the export replaces it only when told to.
    File,
    /// A symbolic link is there; the export refuses it.
    Link,
    /// A directory or another kind of file is there; the export refuses it.
    Other,
}

/// Look at the destination itself, not at what a link on it points to.
#[must_use]
pub fn destination_state(path: &Path) -> DestinationState {
    match std::fs::symlink_metadata(path) {
        Err(_) => DestinationState::Missing,
        Ok(meta) if meta.file_type().is_symlink() => DestinationState::Link,
        Ok(meta) if meta.is_file() => DestinationState::File,
        Ok(_) => DestinationState::Other,
    }
}

/// Write an exported patch to `destination`.
///
/// - A symbolic link, a directory or another special file at the destination is refused.
/// - An existing regular file is refused unless `replace` is true, and then it is replaced by writing
///   a sibling file and renaming it over the destination, so the write never goes through a link or
///   into another name of the same file (a hard link into the source project, say).
/// - A new file is created exclusively, so a file that appears between the check and the write is
///   refused, not overwritten.
/// - A parent directory that cannot be created is an error that names it.
///
/// # Errors
///
/// A sentence saying why nothing was written.
pub fn write_export(destination: &Path, bytes: &[u8], replace: bool) -> Result<(), String> {
    use std::io::Write as _;
    let shown = destination.display();
    match destination_state(destination) {
        DestinationState::Link => {
            return Err(format!(
                "{shown} is a symbolic link; export never writes through a link"
            ));
        }
        DestinationState::Other => {
            return Err(format!("{shown} exists and is not a regular file"));
        }
        DestinationState::File if !replace => {
            return Err(format!("{shown} already exists; it is not replaced"));
        }
        DestinationState::File | DestinationState::Missing => {}
    }
    if let Some(parent) = destination.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    if destination_state(destination) == DestinationState::Missing {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    format!("{shown} appeared while exporting; it is not replaced")
                } else {
                    format!("cannot write {shown}: {error}")
                }
            })?;
        return file
            .write_all(bytes)
            .map_err(|error| format!("cannot write {shown}: {error}"));
    }
    let name = destination
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let temporary =
        destination.with_file_name(format!(".{name}.aporia-export-{}", std::process::id()));
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.flush()))
        .map_err(|error| format!("cannot write {}: {error}", temporary.display()))
        .and_then(|()| {
            std::fs::rename(&temporary, destination)
                .map_err(|error| format!("cannot replace {shown}: {error}"))
        });
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written
}

/// A destination must be a plain file path outside the source project and the workspace.
fn validate_destination(destination: &str, context: &ToolContext) -> Result<PathBuf, ToolFailure> {
    let path = Path::new(destination);
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            "the destination may not contain `..`",
        ));
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| {
                ToolFailure::new(
                    ErrorClass::Io,
                    format!("cannot resolve the destination: {error}"),
                )
            })?
            .join(path)
    };
    match destination_state(&absolute) {
        DestinationState::Missing => {}
        DestinationState::Link => {
            return Err(ToolFailure::new(
                ErrorClass::Denied,
                "the destination is a symbolic link; export never writes through a link",
            ));
        }
        DestinationState::File | DestinationState::Other => {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                "the destination already exists; choose a new file name, an export never replaces one",
            ));
        }
    }
    if let Some(name) = root_containing(
        &absolute,
        &[
            ("the source project", context.source()),
            ("the workspace", context.sandbox().root()),
        ],
    ) {
        return Err(ToolFailure::new(
            ErrorClass::Denied,
            format!("the destination is inside {name}; export writes outside it, never into it"),
        ));
    }
    Ok(absolute)
}

/// The name of the first of `roots` that holds `absolute`, if any.
///
/// The one rule for "is this export destination inside the project or the workspace", used by the
/// tool and by `aporia agent export`: it canonicalises the deepest existing ancestor, so a file
/// that does not exist yet, below directories that do not exist yet, is still compared by where it
/// would really land, and a link anywhere on the way in is followed rather than trusted.
#[must_use]
pub fn root_containing<'a>(absolute: &Path, roots: &[(&'a str, &Path)]) -> Option<&'a str> {
    let near = canonical_parent(absolute);
    roots.iter().find_map(|(name, root)| {
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        near.starts_with(&root).then_some(*name)
    })
}

/// Canonicalise the deepest existing ancestor so a not-yet-created file still compares honestly.
fn canonical_parent(path: &Path) -> PathBuf {
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut current = path.to_path_buf();
    loop {
        if let Ok(mut base) = current.canonicalize() {
            for part in tail.iter().rev() {
                base.push(part);
            }
            return base;
        }
        let Some(name) = current.file_name() else {
            return path.to_path_buf();
        };
        tail.push(name.to_os_string());
        let Some(parent) = current.parent() else {
            return path.to_path_buf();
        };
        current = parent.to_path_buf();
    }
}
