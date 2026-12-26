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
use crate::originals::Originals;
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

/// The file `path` names, for a tool that changes it, with its original kept in the record. A path through a link is refused with the name of the
/// real file: a change is recorded, reverted and exported under the path it was made to, so one file must
/// not be changed under two names.
fn editable(context: &ToolContext, path: &str) -> Result<std::path::PathBuf, ToolFailure> {
    super::files::refuse_credentials(context, path)?;
    let sandbox = context.sandbox();
    let resolved = sandbox
        .resolve(path)
        .map_err(|error| ToolFailure::new(ErrorClass::Denied, format!("{path}: {error}")))?;
    let mut walked = sandbox.root().to_path_buf();
    for part in Path::new(path).components() {
        walked.push(part);
        if fs::symlink_metadata(&walked).is_ok_and(|meta| meta.file_type().is_symlink()) {
            let real = resolved
                .strip_prefix(sandbox.root())
                .unwrap_or(&resolved)
                .to_string_lossy()
                .replace('\\', "/");
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("`{path}` goes through a link; the file is `{real}`, so change that"),
            ));
        }
    }
    originals(context)?
        .keep(&crate::check::workspace_path(path), sandbox.root())
        .map_err(|reason| ToolFailure::new(ErrorClass::Io, reason))?;
    Ok(resolved)
}

fn originals(context: &ToolContext) -> Result<Originals, ToolFailure> {
    Originals::of_workspace(context.sandbox().root(), context.source())
        .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))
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
        refuse_the_notice(content)?;
        let append = json::field(fields, "append")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        if content.len() > MAX_CONTENT_BYTES {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                format!("the content is over {MAX_CONTENT_BYTES} bytes"),
            ));
        }
        let resolved = editable(context, path)?;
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
            "\n{}{}",
            documented(context, path, previous.as_deref(), &bytes)?,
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
        let resolved = editable(context, path)?;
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
        let resolved = editable(context, path)?;
        let original = originals(context)?
            .read(&crate::check::workspace_path(path))
            .map_err(|reason| ToolFailure::new(ErrorClass::Io, reason))?;
        // The identity before the revert is read before anything is written or removed; reading
        // it afterwards would record the restored state as the state that was replaced.
        let before = digest_of(&resolved);
        let change = if let Some(bytes) = original {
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
    // One spelling per file, so that an edit of `./a` and a revert of `a` are about the same file.
    let change = crate::investigation::FileChange {
        path: crate::check::workspace_path(&change.path),
        ..change.clone()
    };
    session.investigation().apply_change(change.clone());
    session
        .journal("change.applied", change.to_json())
        .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))
}

/// What the project's documentation says about the names in this change, ahead of the difference, which may be
/// long and cut. Only what the model was not shown before; empty when there is nothing.
fn documented(
    context: &mut ToolContext,
    path: &str,
    before: Option<&[u8]>,
    after: &[u8],
) -> Result<String, ToolFailure> {
    // A file that was not there is not one that anything was said about.
    let (Some(Ok(old)), Ok(new)) = (before.map(std::str::from_utf8), std::str::from_utf8(after))
    else {
        return Ok(String::new());
    };
    let path = crate::check::workspace_path(path);
    let mut found = crate::passages::about(context.sandbox().root(), &path, old, new);
    found.retain(|passage| super::files::refuse_credentials(context, &passage.path).is_ok());
    let Some(session) = context.session_mut() else {
        return Ok(String::new());
    };
    let investigation = session.investigation();
    found.retain(|passage| {
        // What the agent wrote itself is not the project's word.
        !investigation
            .changes
            .iter()
            .any(|change| crate::check::workspace_path(&change.path) == passage.path)
            && !investigation
                .passages
                .iter()
                .any(|old| old.path == passage.path && old.line == passage.line)
    });
    investigation.passages.extend(found.iter().cloned());
    let mut text = String::new();
    for passage in &found {
        session
            .journal("documentation.quoted", passage.to_json())
            .map_err(|reason| ToolFailure::new(ErrorClass::Internal, reason))?;
        let _ = writeln!(text, "{}", passage.quoted());
    }
    if !text.is_empty() {
        text.insert_str(
            0,
            "What the project's documentation says about what you changed. Behaviour that it describes is meant, so \
             a change that goes against it is not a fix:\n",
        );
    }
    Ok(text)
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
        refuse_the_notice(json::string(fields, "new_text")?)?;
        let path = json::string(fields, "path")?;
        let resolved = editable(context, path)?;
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
            "edited {path} ({} bytes, sha256 {after})\n{}{}",
            edited.len(),
            documented(context, path, Some(&bytes), edited.as_bytes())?,
            describe_change(context, path, Some(&bytes), Some(edited.as_bytes()))
        )))
    }
}

/// `text` with its one occurrence of `old` replaced by `new`, or why there is not exactly one.
///
/// Line endings are not compared: `read_file` does not show them, so a passage copied from a CRLF file
/// arrives with LF. What is put back takes the endings of the passage it replaces (or, for part of a line,
/// of that line), so a file with one kind keeps it and a file with both keeps both.
fn replace_once(text: &str, old: &str, new: &str) -> Result<String, String> {
    let lf = |passage: &str| passage.replace("\r\n", "\n");
    // `shown` is the text with LF endings; `at[i]` is where its byte `i` is in the file.
    let mut shown = String::with_capacity(text.len());
    let mut at = Vec::with_capacity(text.len() + 1);
    for (index, character) in text.char_indices() {
        if character == '\r' && text[index + 1..].starts_with('\n') {
            continue;
        }
        // The `\r` belongs to the newline that follows it.
        let crlf = character == '\n' && text[..index].ends_with('\r');
        let from = if crlf { index - 1 } else { index };
        shown.push(character);
        at.extend((0..character.len_utf8()).map(|offset| from + offset));
    }
    at.push(text.len());
    let old = lf(old);
    // Overlapping occurrences count too: replacing the first of them would be a guess.
    let places: Vec<usize> = (0..shown.len())
        .filter(|place| shown.is_char_boundary(*place) && shown[*place..].starts_with(&old))
        .take(6)
        .collect();
    let place = match places.as_slice() {
        [place] => *place,
        [] => return Err(nearest(text, &old)),
        many => {
            return Err(format!(
                "old_text occurs more than once (at lines {}); include a neighbouring line so that it names one place",
                many.iter()
                    .map(|place| (shown[..*place].matches('\n').count() + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    };
    let (start, end) = (at[place], at[place + old.len()]);
    let passage = &text[start..end];
    // In a file with one kind of ending the new text goes in as it was given.
    let new = if text.contains("\r\n") {
        let new = lf(new);
        if new == old {
            passage.to_string()
        } else {
            with_endings_of(passage, &new, line_ending_near(text, start, end))
        }
    } else {
        new.to_string()
    };
    if new == passage {
        return Err(
            "old_text and new_text are the same, so there is nothing to change".to_string(),
        );
    }
    Ok(format!("{}{new}{}", &text[..start], &text[end..]))
}

/// The ending of the line `start..end` is on: the next one after it, or the last one before it.
fn line_ending_near(text: &str, start: usize, end: usize) -> &'static str {
    let newline = text[end..]
        .find('\n')
        .map(|index| end + index)
        .or_else(|| text[..start].rfind('\n'));
    if newline.is_some_and(|index| text[..index].ends_with('\r')) {
        "\r\n"
    } else {
        "\n"
    }
}

/// `new` (with LF endings) with the endings `passage` has: lines that did not change, at the beginning and
/// at the end, keep their own, and the lines between take that of the first line they replace.
fn with_endings_of(passage: &str, new: &str, otherwise: &'static str) -> String {
    let split = |text: &str| -> Vec<(String, &'static str)> {
        text.split_inclusive('\n')
            .map(|line| match line.strip_suffix('\n') {
                Some(line) => match line.strip_suffix('\r') {
                    Some(line) => (line.to_string(), "\r\n"),
                    None => (line.to_string(), "\n"),
                },
                None => (line.to_string(), ""),
            })
            .collect()
    };
    let same =
        |a: &(String, &str), b: &(String, &str)| a.0 == b.0 && a.1.is_empty() == b.1.is_empty();
    let old = split(passage);
    let mut new = split(new);
    let shorter = old.len().min(new.len());
    let first = (0..shorter)
        .take_while(|index| same(&old[*index], &new[*index]))
        .count();
    let last = (0..shorter - first)
        .take_while(|index| same(&old[old.len() - 1 - index], &new[new.len() - 1 - index]))
        .count();
    let between = old[first..]
        .iter()
        .chain(old[..first].iter().rev())
        .map(|(_, ending)| *ending)
        .find(|ending| !ending.is_empty())
        .unwrap_or(otherwise);
    let (new_count, old_count) = (new.len(), old.len());
    for (index, line) in new.iter_mut().enumerate() {
        if line.1.is_empty() {
            continue;
        }
        line.1 = if index < first {
            old[index].1
        } else if index >= new_count - last {
            old[old_count - (new_count - index)].1
        } else {
            between
        };
    }
    new.iter()
        .flat_map(|(line, ending)| [line.as_str(), *ending])
        .collect()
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

/// A model that sees its own earlier call with the text left out may send it like that again. That is never what
/// a file should hold.
fn refuse_the_notice(text: &str) -> Result<(), ToolFailure> {
    if text.contains(crate::context::ARGUMENT_NOTICE) {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            "this holds the host's note that text was left out of the conversation, not the text itself; read the file with read_file and send all of what it should contain",
        ));
    }
    Ok(())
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

    #[test]
    fn a_file_with_both_line_endings_can_be_edited_anywhere_and_keeps_both() {
        let file = "a\r\nb\nc\nd\r\n";
        assert_eq!(
            replace_once(file, "b\nc", "x\ny").unwrap(),
            "a\r\nx\ny\nd\r\n"
        );
        // A line that grows takes the ending of the line it was on.
        assert_eq!(
            replace_once(file, "c", "c1\nc2").unwrap(),
            "a\r\nb\nc1\nc2\nd\r\n"
        );
        assert_eq!(
            replace_once(file, "d", "d1\nd2").unwrap(),
            "a\r\nb\nc\nd1\r\nd2\r\n"
        );
        // A passage across the two kinds is still one passage.
        assert_eq!(replace_once(file, "a\nb\nc", "z").unwrap(), "z\nd\r\n");
        assert_eq!(replace_once(file, "a\n", "").unwrap(), "b\nc\nd\r\n");
        // Lines that did not change keep their own ending, and no change is no change.
        assert_eq!(
            replace_once(file, "a\nb\nc", "a\nb\nC").unwrap(),
            "a\r\nb\nC\nd\r\n"
        );
        assert_eq!(
            replace_once(file, "b\nc\nd\n", "B\nc\nd\n").unwrap(),
            "a\r\nB\nc\nd\r\n"
        );
        assert!(
            replace_once(file, "a\nb\nc", "a\nb\nc")
                .unwrap_err()
                .contains("the same")
        );
        // The same words in both regions are two places.
        assert!(
            replace_once("p\nq\r\np\r\nq\n", "p\nq", "r")
                .unwrap_err()
                .contains("lines 1, 3")
        );
        assert_eq!(
            replace_once("\u{e9}\r\n\u{e8}\r\n", "\u{e8}", "e\ne").unwrap(),
            "\u{e9}\r\ne\r\ne\r\n"
        );
    }
}
