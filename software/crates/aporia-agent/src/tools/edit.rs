//! Changing the workspace: create, modify, delete and put back.
//!
//! A change is a first-class record: the path, what it did, and the digests before and after.
//! The original project is never written -- the workspace is a copy, and putting a file back means
//! restoring the copy of the source's own bytes. Every write is atomic (a temporary file and a
//! rename), so an interrupted change leaves either the old file or the new one, never half of
//! each. Writing needs approved write permission; the risk gate refuses the call before the
//! path is even resolved.

use super::result::{ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::investigation::ChangeKind;
use crate::json;
use crate::scope::Risk;
use aporia_store::Json;
use aporia_store::digest::sha256_hex;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const OUTPUT_LIMIT: usize = 16 * 1024;
const MAX_CONTENT_BYTES: usize = 1024 * 1024;

/// Register the editing tools.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(EditFile::new()))?;
    registry.register(Box::new(WriteFile::new()))?;
    registry.register(Box::new(DeleteFile::new()))?;
    registry.register(Box::new(RevertFile::new()))?;
    Ok(())
}

fn digest_of(path: &Path) -> Option<String> {
    fs::read(path).ok().map(|bytes| sha256_hex(&bytes))
}

static TEMPORARY_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A name for the temporary file that cannot be a project file: the target's own name, kept whole
/// and extended, plus the process and a counter. `with_extension` replaced the extension instead,
/// so `rule.py` and `rule.txt` shared a temporary and a project's own `rule.aporia-tmp` was
/// overwritten and then renamed away without being recorded.
fn temporary_name(path: &Path) -> std::path::PathBuf {
    let name = path
        .file_name()
        .map_or_else(|| "file".into(), std::ffi::OsStr::to_os_string);
    let mut temporary = std::ffi::OsString::from(".");
    temporary.push(name);
    temporary.push(format!(
        ".{}.{}.aporia-tmp",
        std::process::id(),
        TEMPORARY_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    path.with_file_name(temporary)
}

/// Write the bytes to the workspace atomically: a temporary file beside the target, synced, then
/// renamed over it. The temporary is created exclusively, so it never follows a link or replaces
/// a file that was already there.
fn write_atomically(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write as _;
    let temporary = temporary_name(path);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|error| error.to_string())?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = written {
        let _ = fs::remove_file(&temporary);
        return Err(error.to_string());
    }
    fs::rename(&temporary, path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        error.to_string()
    })
}

struct WriteFile {
    meta: ToolMeta,
}

impl WriteFile {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "write_file",
                "Create a file, or replace the WHOLE of an existing one, in the workspace copy: anything not in `content` is gone. To change part of a file use edit_file. The original project is never written. The change is recorded with the digests before and after.",
                r#"{"type":"object","properties":{"path":{"type":"string","minLength":1},"content":{"type":"string"},"append":{"type":"boolean"}},"required":["path","content"],"additionalProperties":false}"#,
                Risk::WorkspaceWrite,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for WriteFile {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let path = json::string(fields, "path")?;
        let content = json::string(fields, "content")?;
        let append = json::field(fields, "append")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        if content.len() > MAX_CONTENT_BYTES {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("the content is over {MAX_CONTENT_BYTES} bytes"),
            ));
        }
        let resolved = context
            .sandbox()
            .resolve(path)
            .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{path}: {error}")))?;
        if resolved.is_dir() {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("`{path}` is a directory"),
            ));
        }
        let before = digest_of(&resolved);
        let previous = fs::read(&resolved).ok();
        let mut bytes = if append {
            previous.clone().unwrap_or_default()
        } else {
            Vec::new()
        };
        bytes.extend_from_slice(content.as_bytes());
        if let Some(parent) = resolved.parent() {
            let _ = fs::create_dir_all(parent);
        }
        write_atomically(&resolved, &bytes)
            .map_err(|error| ToolFailure::new(ErrorClass::Io, format!("{path}: {error}")))?;
        let after = digest_of(&resolved).unwrap_or_default();

        let change = crate::investigation::FileChange {
            path: path.to_string(),
            kind: if before.is_none() {
                ChangeKind::Created
            } else {
                ChangeKind::Modified
            },
            before,
            after: Some(after.clone()),
        };
        record_change(context, &change)?;
        let mut text = format!("wrote {path} ({} bytes, sha256 {after})", bytes.len());
        let _ = write!(
            text,
            "\n{}",
            describe_change(context, path, previous.as_deref(), Some(&bytes))
        );
        Ok(ToolOutput::text(text))
    }
}

struct DeleteFile {
    meta: ToolMeta,
}

impl DeleteFile {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "delete_file",
                "Delete a file from the workspace copy. The original project is never written. The change is recorded.",
                r#"{"type":"object","properties":{"path":{"type":"string","minLength":1}},"required":["path"],"additionalProperties":false}"#,
                Risk::WorkspaceWrite,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for DeleteFile {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let path = json::string(fields, "path")?;
        let resolved = context
            .sandbox()
            .resolve(path)
            .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{path}: {error}")))?;
        if !resolved.is_file() {
            return Err(ToolFailure::new(
                ErrorClass::NotFound,
                format!("`{path}` is not a file in the workspace"),
            ));
        }
        let previous = fs::read(&resolved).unwrap_or_default();
        let before = digest_of(&resolved);
        fs::remove_file(&resolved).map_err(|error| {
            ToolFailure::new(ErrorClass::Io, format!("cannot delete `{path}`: {error}"))
        })?;
        let change = crate::investigation::FileChange {
            path: path.to_string(),
            kind: ChangeKind::Deleted,
            before,
            after: None,
        };
        record_change(context, &change)?;
        Ok(ToolOutput::text(format!(
            "deleted {path}\n{}",
            describe_change(context, path, Some(&previous), None)
        )))
    }
}

struct RevertFile {
    meta: ToolMeta,
}

impl RevertFile {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "revert_file",
                "Put a workspace file back to the original project's bytes, or remove it if the original had no such file.",
                r#"{"type":"object","properties":{"path":{"type":"string","minLength":1}},"required":["path"],"additionalProperties":false}"#,
                Risk::WorkspaceWrite,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for RevertFile {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let path = json::string(fields, "path")?;
        let resolved = context
            .sandbox()
            .resolve(path)
            .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{path}: {error}")))?;
        // The original bytes live in the source project, which the copy was made from and which
        // the agent never writes.
        let original = context.source().join(path);
        // The identity before the revert is read before anything is written or removed; reading
        // it afterwards would record the restored state as the state that was replaced.
        let before = digest_of(&resolved);
        let change = if original.is_file() {
            let bytes = fs::read(&original).map_err(|error| {
                ToolFailure::new(ErrorClass::Io, format!("cannot read the original: {error}"))
            })?;
            write_atomically(&resolved, &bytes)
                .map_err(|error| ToolFailure::new(ErrorClass::Io, format!("{path}: {error}")))?;
            crate::investigation::FileChange {
                path: path.to_string(),
                kind: ChangeKind::Modified,
                before,
                after: Some(sha256_hex(&bytes)),
            }
        } else {
            let _ = fs::remove_file(&resolved);
            crate::investigation::FileChange {
                path: path.to_string(),
                kind: ChangeKind::Deleted,
                before,
                after: None,
            }
        };
        record_change(context, &change)?;
        Ok(ToolOutput::text(format!("reverted {path}")))
    }
}

/// Record the change in the investigation, when the tool has a session.
fn record_change(
    context: &mut ToolContext,
    change: &crate::investigation::FileChange,
) -> Result<(), ToolFailure> {
    let Some(session) = context.session_mut() else {
        return Ok(());
    };
    session.investigation().apply_change(change.clone());
    session
        .journal("change.applied", change.to_json())
        .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))
}

/// What this call did to the file, for the model to read: first a warning when it took away a name the
/// workspace still uses, then the difference from the text it replaced. Compared with the file as it was
/// just before the call and not with the original, so a second change shows what the second change did.
fn describe_change(
    context: &ToolContext,
    path: &str,
    before: Option<&[u8]>,
    after: Option<&[u8]>,
) -> String {
    if before == after {
        return "the content is the same as it was, so nothing changed".to_string();
    }
    let (Ok(old), Ok(new)) = (
        before.map(std::str::from_utf8).transpose(),
        after.map(std::str::from_utf8).transpose(),
    ) else {
        return "the file is not text, so no difference is shown".to_string();
    };
    let warning = crate::symbols::lost_names(
        context.sandbox().root(),
        path,
        old.unwrap_or_default(),
        new.unwrap_or_default(),
    );
    let diff = crate::diff::unified_file_diff(path, old, new);
    match warning {
        Some(warning) => format!("{warning}\n{diff}"),
        None => diff,
    }
}

struct EditFile {
    meta: ToolMeta,
}

impl EditFile {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "edit_file",
                "Replace one passage of an existing file in the workspace copy and leave the rest of it alone. `old_text` must be copied exactly from the file, with its indentation, and must occur once: include a neighbouring line if it occurs more often. The original project is never written.",
                r#"{"type":"object","properties":{"path":{"type":"string","minLength":1},"old_text":{"type":"string","minLength":1,"description":"the exact lines to replace, as they are in the file"},"new_text":{"type":"string","description":"what to put there; empty deletes the passage"}},"required":["path","old_text","new_text"],"additionalProperties":false}"#,
                Risk::WorkspaceWrite,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for EditFile {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let path = json::string(fields, "path")?;
        let resolved = context
            .sandbox()
            .resolve(path)
            .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{path}: {error}")))?;
        if !resolved.is_file() {
            return Err(ToolFailure::new(
                ErrorClass::NotFound,
                format!("`{path}` is not a file in the workspace; write_file creates one"),
            ));
        }
        let bytes = fs::read(&resolved)
            .map_err(|error| ToolFailure::new(ErrorClass::Io, format!("{path}: {error}")))?;
        let current = std::str::from_utf8(&bytes).map_err(|_| {
            ToolFailure::new(
                ErrorClass::Unsupported,
                format!("`{path}` is not UTF-8 text"),
            )
        })?;
        let edited = replace_once(
            current,
            json::string(fields, "old_text")?,
            json::string(fields, "new_text")?,
        )
        .map_err(|reason| {
            ToolFailure::new(ErrorClass::InvalidArguments, format!("{path}: {reason}"))
        })?;
        if edited.len() > MAX_CONTENT_BYTES {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("the edited file would be over {MAX_CONTENT_BYTES} bytes"),
            ));
        }
        write_atomically(&resolved, edited.as_bytes())
            .map_err(|error| ToolFailure::new(ErrorClass::Io, format!("{path}: {error}")))?;
        let after = sha256_hex(edited.as_bytes());
        record_change(
            context,
            &crate::investigation::FileChange {
                path: path.to_string(),
                kind: ChangeKind::Modified,
                before: Some(sha256_hex(&bytes)),
                after: Some(after.clone()),
            },
        )?;
        Ok(ToolOutput::text(format!(
            "edited {path} ({} bytes, sha256 {after})\n{}",
            edited.len(),
            describe_change(context, path, Some(&bytes), Some(edited.as_bytes()))
        )))
    }
}

/// `text` with its one occurrence of `old` replaced by `new`, or why there is not exactly one. A file
/// with CRLF endings is matched by a passage written with LF, and keeps its endings.
fn replace_once(text: &str, old: &str, new: &str) -> Result<String, String> {
    let crlf = |passage: &str| passage.replace("\r\n", "\n").replace('\n', "\r\n");
    let (old, new) = if text.contains("\r\n") {
        (crlf(old), crlf(new))
    } else {
        (old.to_string(), new.to_string())
    };
    if old == new {
        return Err(
            "old_text and new_text are the same, so there is nothing to change".to_string(),
        );
    }
    // Overlapping occurrences count too: replacing the first of them would be a guess.
    let places: Vec<usize> = (0..text.len())
        .filter(|at| text.is_char_boundary(*at) && text[*at..].starts_with(&old))
        .take(6)
        .collect();
    match places.as_slice() {
        [at] => Ok(format!("{}{new}{}", &text[..*at], &text[at + old.len()..])),
        [] => Err(nearest(text, &old)),
        many => Err(format!(
            "old_text occurs more than once (at lines {}); include a neighbouring line so that it names one place",
            many.iter()
                .map(|at| (text[..*at].matches('\n').count() + 1).to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Why a passage was not found, with the file's own text when it differs only in spacing: a model that
/// lost the indentation needs the exact lines, not to be told again that they must be exact.
fn nearest(text: &str, old: &str) -> String {
    let wanted: Vec<&str> = old
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let lines: Vec<&str> = text.lines().collect();
    if !wanted.is_empty() {
        for start in 0..lines.len() {
            let mut matched = 0;
            let mut end = start;
            while end < lines.len() && matched < wanted.len() {
                let line = lines[end].trim();
                if line == wanted[matched] {
                    matched += 1;
                } else if !(line.is_empty() && matched > 0) {
                    break;
                }
                end += 1;
            }
            if matched == wanted.len() {
                return format!(
                    "old_text is not in the file with that spacing. Lines {} to {end} are the same but for spacing; copy them exactly:\n{}",
                    start + 1,
                    lines[start..end].join("\n")
                );
            }
        }
    }
    "old_text is not in the file; read_file shows its exact text".to_string()
}

#[cfg(test)]
mod tests {
    use super::replace_once;

    #[test]
    fn a_passage_is_replaced_only_when_it_names_one_place() {
        assert_eq!(
            replace_once("a\nb\nc\n", "b\n", "x\ny\n").unwrap(),
            "a\nx\ny\nc\n"
        );
        assert_eq!(replace_once("a b c", " b", "").unwrap(), "a c");
        let twice = replace_once("x = 1\ny\nx = 1\n", "x = 1", "x = 2").unwrap_err();
        assert!(twice.contains("lines 1, 3"), "{twice}");
        assert!(
            replace_once("aaa", "aa", "b")
                .unwrap_err()
                .contains("more than once")
        );
        assert!(
            replace_once("abc", "b", "b")
                .unwrap_err()
                .contains("nothing to change")
        );
        assert_eq!(replace_once("é = 1\n", "é", "è").unwrap(), "è = 1\n");
    }

    #[test]
    fn a_passage_that_lost_its_indentation_is_answered_with_the_files_own_lines() {
        let text = "def f():\n    for i in x:\n        go(i)\n\n    return 1\n";
        let error = replace_once(text, "for i in x:\ngo(i)\nreturn 1", "").unwrap_err();
        assert!(error.contains("Lines 2 to 5"), "{error}");
        assert!(
            error.contains("    for i in x:\n        go(i)\n\n    return 1"),
            "{error}"
        );
        let nowhere = replace_once(text, "while True:", "").unwrap_err();
        assert!(nowhere.contains("not in the file; read_file"), "{nowhere}");
    }

    #[test]
    fn a_file_with_crlf_endings_is_matched_and_keeps_them() {
        assert_eq!(
            replace_once("a\r\nb\r\nc\r\n", "a\nb", "x\ny").unwrap(),
            "x\r\ny\r\nc\r\n"
        );
    }
}
