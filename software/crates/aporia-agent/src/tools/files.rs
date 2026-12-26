//! Reading and searching the workspace: bounded, contained, and honest about truncation.
//!
//! These are the agent's eyes after the initial scan. Every path resolves through the sandbox's
//! containment check, every walk skips the same ignored directories the copy skipped, and every
//! result says when it stopped early. Search is literal substring matching, not regex: the model
//! gets a capability the host can bound and explain, and the schema says exactly that.

use super::result::{ErrorClass, ToolFailure, ToolOutput, ToolResult};
use super::{Tool, ToolContext, ToolMeta};
use crate::json;
use crate::scope::Risk;
use aporia_sandbox::{IGNORE_FILE, IgnoreList, PathError, holds_credentials};
use aporia_store::Json;
use aporia_store::digest::sha256_hex;
use std::fmt::Write as _;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};

const OUTPUT_LIMIT: usize = 32 * 1024;
/// How many lines one ranged read may ask for.
const RANGE_MAX: u64 = 500;
/// What one read shows at most: the output limit, less room for the line that says what was left out.
const SHOWN_MAX: usize = OUTPUT_LIMIT - 1024;
pub(super) const SCAN_CAP: usize = 20_000;
const SEARCH_FILE_MAX: u64 = 1024 * 1024;
const LINE_DISPLAY: usize = 512;

/// Register the file tools.
pub fn register(registry: &mut super::Registry) -> Result<(), String> {
    registry.register(Box::new(ListFiles::new()))?;
    registry.register(Box::new(SearchFiles::new()))?;
    registry.register(Box::new(SearchText::new()))?;
    registry.register(Box::new(ReadFile::new()))?;
    registry.register(Box::new(ReadFileRange::new()))?;
    Ok(())
}

struct ListFiles {
    meta: ToolMeta,
}

impl ListFiles {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "list_files",
                "List files under a workspace directory, skipping ignored directories. Bounded; says when truncated.",
                r#"{"type":"object","properties":{"path":{"type":"string","description":"directory relative to the workspace root; default the root"},"max_entries":{"type":"integer","minimum":1,"maximum":2000}},"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for ListFiles {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        // Both live models (#87) asked for `""`, meaning the root, and were told the path was empty.
        let start = json::optional_string(fields, "path")?
            .filter(|path| !path.is_empty())
            .unwrap_or(".");
        let max = json::optional_u64(fields, "max_entries")?.unwrap_or(200) as usize;
        let directory = resolve_directory(context, start)?;
        let (files, truncated) = walk_files(context.sandbox().root(), &directory, max);
        let mut text = files.join("\n");
        if truncated {
            let _ = write!(text, "\n[listing truncated at {max} files]");
        }
        if files.is_empty() && !truncated {
            text = format!("no files under `{start}`");
        }
        Ok(ToolOutput {
            text,
            data: Json::object(vec![
                ("path", Json::text(start)),
                ("files", Json::Arr(files.iter().map(Json::text).collect())),
                ("truncated", Json::Bool(truncated)),
            ]),
            artifacts: Vec::new(),
        })
    }
}

struct SearchFiles {
    meta: ToolMeta,
}

impl SearchFiles {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "search_files",
                "Find files whose relative path contains a literal substring (case-insensitive). Bounded.",
                r#"{"type":"object","properties":{"pattern":{"type":"string","minLength":1,"maxLength":256},"path":{"type":"string"},"max_matches":{"type":"integer","minimum":1,"maximum":500}},"required":["pattern"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for SearchFiles {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let pattern = json::string(fields, "pattern")?.to_ascii_lowercase();
        let start = json::optional_string(fields, "path")?.unwrap_or(".");
        let max = json::optional_u64(fields, "max_matches")?.unwrap_or(100) as usize;
        let directory = resolve_directory(context, start)?;
        let (files, scan_truncated) = walk_files(context.sandbox().root(), &directory, SCAN_CAP);
        let matches: Vec<String> = files
            .into_iter()
            .filter(|path| path.to_ascii_lowercase().contains(&pattern))
            .take(max)
            .collect();
        let truncated = scan_truncated || matches.len() == max;
        let mut text = matches.join("\n");
        if truncated {
            text.push_str("\n[search stopped at a limit; more may exist]");
        }
        if matches.is_empty() && !truncated {
            text = format!("no file path contains `{pattern}`");
        }
        Ok(ToolOutput {
            text,
            data: Json::object(vec![
                (
                    "matches",
                    Json::Arr(matches.iter().map(Json::text).collect()),
                ),
                ("truncated", Json::Bool(truncated)),
            ]),
            artifacts: Vec::new(),
        })
    }
}

struct SearchText {
    meta: ToolMeta,
}

impl SearchText {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "search_text",
                "Search file contents for a literal substring and return path:line: text. Skips files over 1 MiB. Bounded.",
                r#"{"type":"object","properties":{"pattern":{"type":"string","minLength":1,"maxLength":256},"path":{"type":"string","description":"directory or file to search; default the workspace root"},"max_matches":{"type":"integer","minimum":1,"maximum":200},"case_sensitive":{"type":"boolean"}},"required":["pattern"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for SearchText {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let raw_pattern = json::string(fields, "pattern")?;
        let case_sensitive = json::field(fields, "case_sensitive")
            .and_then(Json::as_bool)
            .unwrap_or(false);
        let pattern = if case_sensitive {
            raw_pattern.to_string()
        } else {
            raw_pattern.to_ascii_lowercase()
        };
        let start = json::optional_string(fields, "path")?.unwrap_or(".");
        let max = json::optional_u64(fields, "max_matches")?.unwrap_or(50) as usize;
        let (files, scan_truncated) = files_to_search(context, start)?;

        let mut matches: Vec<Json> = Vec::new();
        let mut lines_out = String::new();
        let mut scanned = 0u64;
        let mut skipped_large = 0u64;
        let mut hit_limit = false;
        for relative in &files {
            if matches.len() >= max {
                hit_limit = true;
                break;
            }
            let Ok(path) = context.sandbox().resolve(relative) else {
                continue;
            };
            let Ok(metadata) = fs::metadata(&path) else {
                continue;
            };
            if metadata.len() > SEARCH_FILE_MAX {
                skipped_large += 1;
                continue;
            }
            let Ok(bytes) = fs::read(&path) else {
                continue;
            };
            scanned += 1;
            let text = String::from_utf8_lossy(&bytes);
            for (index, line) in text.lines().enumerate() {
                let haystack = if case_sensitive {
                    line.to_string()
                } else {
                    line.to_ascii_lowercase()
                };
                if haystack.contains(&pattern) {
                    let shown: String = line.chars().take(LINE_DISPLAY).collect();
                    let _ = writeln!(lines_out, "{relative}:{}: {shown}", index + 1);
                    matches.push(Json::object(vec![
                        ("path", Json::text(relative)),
                        ("line", Json::count((index + 1) as u64)),
                        ("text", Json::text(shown)),
                    ]));
                    if matches.len() >= max {
                        break;
                    }
                }
            }
        }
        let truncated = scan_truncated || hit_limit || matches.len() >= max;
        if truncated {
            lines_out.push_str("[search stopped at a limit; more may exist]\n");
        }
        if matches.is_empty() && !truncated {
            lines_out = format!("no match for `{raw_pattern}` in {scanned} scanned files\n");
        }
        let _ = writeln!(
            lines_out,
            "[scanned {scanned} files, skipped {skipped_large} over 1 MiB]"
        );
        Ok(ToolOutput {
            text: lines_out,
            data: Json::object(vec![
                ("matches", Json::Arr(matches)),
                ("files_scanned", Json::count(scanned)),
                ("files_skipped_large", Json::count(skipped_large)),
                ("truncated", Json::Bool(truncated)),
            ]),
            artifacts: Vec::new(),
        })
    }
}

struct ReadFile {
    meta: ToolMeta,
}

impl ReadFile {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "read_file",
                "Read one workspace file from its start, at most 31 KiB of it, and say which lines were shown. For the rest of a longer file use read_file_range; to find the place first, search_text.",
                r#"{"type":"object","properties":{"path":{"type":"string","minLength":1},"max_bytes":{"type":"integer","minimum":1}},"required":["path"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for ReadFile {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let path = json::string(fields, "path")?;
        let limit = json::optional_u64(fields, "max_bytes")?
            .and_then(|asked| usize::try_from(asked).ok())
            .map_or(SHOWN_MAX, |asked| asked.min(SHOWN_MAX));
        let resolved = resolve_file(context, path)?;
        let failed =
            |error| ToolFailure::new(ErrorClass::Io, format!("cannot read `{path}`: {error}"));
        let file = fs::File::open(&resolved).map_err(failed)?;
        let size = file.metadata().map_err(failed)?.len();
        // The whole file when a range could be read of it, because then its number of lines is worth knowing.
        let enough = if size > SEARCH_FILE_MAX {
            limit as u64 + 1
        } else {
            SEARCH_FILE_MAX
        };
        let mut bytes = Vec::new();
        file.take(enough).read_to_end(&mut bytes).map_err(failed)?;
        let lines = String::from_utf8_lossy(&bytes).lines().count();
        let truncated = bytes.len() > limit;
        bytes.truncate(whole_lines(&bytes, limit));
        let digest = sha256_hex(&bytes);
        let text = String::from_utf8_lossy(&bytes).to_string();
        let mut shown = format!("{path} ({} bytes, sha256 {digest}):\n{text}", bytes.len());
        if truncated {
            let ended = bytes.ends_with(b"\n");
            let last = text.lines().count();
            let _ = if size > SEARCH_FILE_MAX {
                write!(
                    shown,
                    "\n[this is the start, {} of {size} bytes; of a file over 1 MiB only the start can be read]",
                    bytes.len()
                )
            } else {
                write!(
                    shown,
                    "\n[lines 1 to {last} of {lines} shown; read_file_range reads on from start_line {}, at most {RANGE_MAX} lines a call]",
                    last + usize::from(ended)
                )
            };
        }
        Ok(ToolOutput {
            text: shown,
            data: Json::object(vec![
                ("path", Json::text(path)),
                ("bytes", Json::count(bytes.len() as u64)),
                ("sha256", Json::text(digest)),
                ("truncated", Json::Bool(truncated)),
            ]),
            artifacts: Vec::new(),
        })
    }
}

/// How much of `bytes` to show for at most `limit` of them: up to the end of a line, or of a character
/// where one line is longer than that.
fn whole_lines(bytes: &[u8], limit: usize) -> usize {
    if bytes.len() <= limit {
        return bytes.len();
    }
    if let Some(end) = bytes[..limit].iter().rposition(|byte| *byte == b'\n') {
        return end + 1;
    }
    // A byte 10xxxxxx continues a character.
    (0..=limit)
        .rev()
        .find(|end| bytes[*end] & 0b1100_0000 != 0b1000_0000)
        .unwrap_or(limit)
}

struct ReadFileRange {
    meta: ToolMeta,
}

impl ReadFileRange {
    fn new() -> Self {
        Self {
            meta: ToolMeta::new(
                "read_file_range",
                "Read an inclusive line range (at most 500 lines) with line numbers. Files over 1 MiB are refused.",
                r#"{"type":"object","properties":{"path":{"type":"string","minLength":1},"start_line":{"type":"integer","minimum":1},"end_line":{"type":"integer","minimum":1}},"required":["path","start_line","end_line"],"additionalProperties":false}"#,
                Risk::ReadOnly,
                OUTPUT_LIMIT,
            ),
        }
    }
}

impl Tool for ReadFileRange {
    fn meta(&self) -> &ToolMeta {
        &self.meta
    }

    fn run(&self, context: &mut ToolContext, arguments: &Json) -> ToolResult {
        let fields = crate::json::fields(arguments).expect("validated object");
        let path = json::string(fields, "path")?;
        let start = json::u64_value(fields, "start_line")?;
        let mut end = json::u64_value(fields, "end_line")?;
        if end < start || end - start + 1 > RANGE_MAX {
            return Err(ToolFailure::new(
                ErrorClass::InvalidArguments,
                "end_line must be at least start_line and the range at most 500 lines",
            ));
        }
        let resolved = resolve_file(context, path)?;
        let metadata = fs::metadata(&resolved).map_err(|error| {
            ToolFailure::new(ErrorClass::Io, format!("cannot stat `{path}`: {error}"))
        })?;
        if metadata.len() > SEARCH_FILE_MAX {
            return Err(ToolFailure::new(
                ErrorClass::Unsupported,
                format!("`{path}` is over 1 MiB; range reading supports files up to 1 MiB"),
            ));
        }
        let bytes = fs::read(&resolved).map_err(|error| {
            ToolFailure::new(ErrorClass::Io, format!("cannot read `{path}`: {error}"))
        })?;
        let text = String::from_utf8_lossy(&bytes);
        let total = text.lines().count() as u64;
        let (mut shown, mut stopped) = (String::new(), false);
        if start > total.max(1) {
            // Not a failure. A model that pages through a file keeps asking for the next range until it
            // gets nothing back; a real one (#87) answered an error here by asking for the range after
            // it, nine times, to the end of its budget. An empty page that says where the file ends is
            // what paging expects, and it is the truth.
            shown = format!(
                "(end of file: `{path}` has {total} lines, so there is nothing at or after line {start}; \
                 the lines before it are all there is)\n"
            );
        }
        for (index, line) in text.lines().enumerate() {
            let number = index as u64 + 1;
            if number >= start && number <= end {
                // The first line is shown whatever its length, so that a call always gets further.
                if number > start && shown.len() + line.len() > SHOWN_MAX {
                    let _ = writeln!(
                        shown,
                        "[lines {start} to {} of {total}; this is all that one read shows; go on with start_line {number}]",
                        number - 1
                    );
                    end = number - 1;
                    stopped = true;
                    break;
                }
                let _ = writeln!(shown, "{number}: {line}");
            }
            if number > end {
                break;
            }
        }
        end = end.min(total);
        if !stopped && start <= end {
            let _ = writeln!(shown, "[lines {start} to {end} of {total}]");
        }
        Ok(ToolOutput {
            text: shown,
            data: Json::object(vec![
                ("path", Json::text(path)),
                ("start_line", Json::count(start)),
                ("end_line", Json::count(end)),
                ("total_lines", Json::count(total)),
            ]),
            artifacts: Vec::new(),
        })
    }
}

fn map_path_error(error: &PathError, name: &str) -> ToolFailure {
    match error {
        PathError::Empty | PathError::Absolute => {
            ToolFailure::new(ErrorClass::InvalidArguments, format!("`{name}`: {error}"))
        }
        PathError::Escapes(_) => ToolFailure::new(
            ErrorClass::Denied,
            format!("`{name}` leaves the workspace; only contained paths are permitted"),
        ),
        PathError::Io(_) => ToolFailure::new(
            ErrorClass::NotFound,
            format!("`{name}` does not resolve to anything in the workspace"),
        ),
    }
}

/// The files a text search of `name` reads: one, or everything below a directory.
fn files_to_search(context: &ToolContext, name: &str) -> Result<(Vec<String>, bool), ToolFailure> {
    let root = context.sandbox().root();
    if let Ok(path) = context.sandbox().resolve(name)
        && path.is_file()
    {
        refuse_credentials(context, name)?;
        let relative = path.strip_prefix(root).unwrap_or(&path);
        return Ok((vec![relative.to_string_lossy().replace('\\', "/")], false));
    }
    let (files, truncated) = walk_files(root, &resolve_directory(context, name)?, SCAN_CAP);
    Ok((without_credentials(context, files), truncated))
}

fn resolve_directory(context: &ToolContext, name: &str) -> Result<PathBuf, ToolFailure> {
    let path = context
        .sandbox()
        .resolve(name)
        .map_err(|error| map_path_error(&error, name))?;
    if path.is_file() {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("`{name}` is a file, not a directory; read_file shows what is in it"),
        ));
    }
    if !path.is_dir() {
        return Err(ToolFailure::new(
            ErrorClass::NotFound,
            format!(
                "`{name}` is not a directory in the workspace. {}",
                directories_near(context.sandbox().root(), &path)
            ),
        ));
    }
    Ok(path)
}

/// No tool reads or writes a file that holds credentials, whether it was left out of the copy or put in for the
/// programs that need it. What a tool returns is sent to the model.
pub(super) fn refuse_credentials(context: &ToolContext, name: &str) -> Result<(), ToolFailure> {
    let resolved = context.sandbox().resolve(name).ok();
    let root = context.sandbox().root();
    let asked = root.join(name);
    let list = ignore_list(context)?;
    let place = resolved
        .as_deref()
        .and_then(|path| path.strip_prefix(root).ok())
        .map(|path| path.to_string_lossy().replace('\\', "/"));
    if [Some(crate::check::workspace_path(name)), place]
        .iter()
        .flatten()
        .any(|path| list.names(path, false).is_some())
    {
        return Err(ToolFailure::new(
            ErrorClass::Denied,
            format!(
                "`{name}` is not shown and not changed: the project's {IGNORE_FILE} says that it stays out. \
                 Work without what is in it"
            ),
        ));
    }
    let found = resolved
        .as_deref()
        .and_then(holds_credentials)
        .or_else(|| holds_credentials(&asked));
    match found {
        None => Ok(()),
        Some(what) => Err(ToolFailure::new(
            ErrorClass::Denied,
            format!(
                "`{name}` holds {what}, so it is not shown and not changed. Work without what is in it; \
                 the code that reads it says which names it expects"
            ),
        )),
    }
}

/// What the project says must stay out. Such a file is in the workspace when the person put it there for the
/// programs, or when one of them made it.
fn ignore_list(context: &ToolContext) -> Result<IgnoreList, ToolFailure> {
    IgnoreList::of(context.source()).map_err(|error| ToolFailure::new(ErrorClass::Denied, error))
}

/// The files of a walk whose content may be shown.
pub(super) fn without_credentials(context: &ToolContext, files: Vec<String>) -> Vec<String> {
    let root = context.sandbox().root();
    // A list that cannot be read any more names everything.
    let Ok(list) = ignore_list(context) else {
        return Vec::new();
    };
    files
        .into_iter()
        .filter(|file| list.names(file, false).is_none())
        .filter(|file| holds_credentials(&root.join(file)).is_none())
        .collect()
}

fn resolve_file(context: &ToolContext, name: &str) -> Result<PathBuf, ToolFailure> {
    refuse_credentials(context, name)?;
    let path = context
        .sandbox()
        .resolve(name)
        .map_err(|error| map_path_error(&error, name))?;
    if path.is_dir() {
        return Err(ToolFailure::new(
            ErrorClass::InvalidArguments,
            format!("`{name}` is a directory, not a file; list_files shows what is in it"),
        ));
    }
    if !path.is_file() {
        let mut message = format!("`{name}` is not a file in the workspace");
        if let Some(better) = suggest_path(context.sandbox().root(), name) {
            // A model that was handed the project's path on the command line tends to put it in front
            // of every file name, and without a pointer it repeats the same wrong path until its turns
            // run out (seen with a real model, #87). Say what the workspace-relative name is.
            let _ = write!(
                message,
                "; paths are relative to the workspace root. Did you mean `{better}`?"
            );
        } else {
            message.push_str("; paths are relative to the workspace root (list_files shows them)");
        }
        return Err(ToolFailure::new(ErrorClass::NotFound, message));
    }
    Ok(path)
}

/// The directories there are where `missing` was looked for: those directly in its nearest parent that exists.
/// Live runs 28 and 29 searched `tests` and `test` in turn, four times, in a package that has neither.
fn directories_near(root: &Path, missing: &Path) -> String {
    const SHOWN: usize = 12;
    let parent = missing
        .ancestors()
        .skip(1)
        .find(|path| path.is_dir() && path.starts_with(root))
        .unwrap_or(root);
    let (files, _) = walk_files(root, parent, 5_000);
    let inside = parent.strip_prefix(root).unwrap_or(Path::new(""));
    let below = inside.to_string_lossy().replace('\\', "/");
    let prefix = if below.is_empty() {
        String::new()
    } else {
        format!("{below}/")
    };
    let found: std::collections::BTreeSet<&str> = files
        .iter()
        .filter_map(|file| file.strip_prefix(&prefix)?.split_once('/'))
        .map(|(directory, _)| directory)
        .collect();
    let place = if below.is_empty() {
        "the workspace root".to_string()
    } else {
        format!("`{below}`")
    };
    if found.is_empty() {
        return format!("There are no directories in {place}");
    }
    let shown: Vec<String> = found
        .iter()
        .take(SHOWN)
        .map(|directory| format!("`{prefix}{directory}`"))
        .collect();
    let more = if found.len() > SHOWN {
        format!(" and {} more", found.len() - SHOWN)
    } else {
        String::new()
    };
    format!("The directories in {place} are {}{more}", shown.join(", "))
}

/// The workspace file the model most likely meant by `name`, which names none: the longest workspace
/// path that `name` ends with (`examples/demo/rule.py` for `rule.py`), or else the only workspace path
/// that ends with `name` (`src/rule.py` for `rule.py`). `None` when there is no such file or it is
/// ambiguous, because a wrong suggestion is worse than none.
fn suggest_path(root: &Path, name: &str) -> Option<String> {
    let wanted = name.trim().trim_start_matches("./").replace('\\', "/");
    if wanted.is_empty() {
        return None;
    }
    let (files, _) = walk_files(root, root, 5_000);
    let mut prefixed: Vec<&String> = files
        .iter()
        .filter(|file| wanted.ends_with(&format!("/{file}")))
        .collect();
    prefixed.sort_by_key(|file| std::cmp::Reverse(file.len()));
    if let Some(best) = prefixed.first() {
        return Some((*best).clone());
    }
    let mut suffixed = files
        .iter()
        .filter(|file| file.ends_with(&format!("/{wanted}")));
    match (suffixed.next(), suffixed.next()) {
        (Some(only), None) => Some(only.clone()),
        _ => None,
    }
}

/// Walk regular files under `directory`, relative to `root`, in sorted order, skipping ignored
/// directories and any link (a program the agent ran could have made one). Bounded by `cap`.
pub(super) fn walk_files(root: &Path, directory: &Path, cap: usize) -> (Vec<String>, bool) {
    let mut files = Vec::new();
    let mut stack = vec![directory.to_path_buf()];
    let mut truncated = false;
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        let mut entries: Vec<fs::DirEntry> = entries.filter_map(Result::ok).collect();
        entries.sort_by_key(fs::DirEntry::file_name);
        // Reverse because the stack is LIFO; the result stays in sorted order.
        for entry in entries.into_iter().rev() {
            let Ok(metadata) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if metadata.file_type().is_symlink() || is_reparse_point(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                if aporia_sandbox::is_left_out(&entry.path()) {
                    continue;
                }
                stack.push(entry.path());
                continue;
            }
            if !metadata.is_file() {
                continue;
            }
            if files.len() >= cap {
                truncated = true;
                break;
            }
            if let Ok(relative) = entry.path().strip_prefix(root) {
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
        if truncated {
            break;
        }
    }
    files.sort();
    (files, truncated)
}

#[cfg(windows)]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_metadata: &fs::Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::ToolCall;
    use crate::tools::{Registry, dispatch};
    use aporia_sandbox::Sandbox;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Temp(PathBuf);

    impl Temp {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "aporia-files-{tag}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).expect("temp");
            Self(path)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn fixture() -> (Temp, Temp, Sandbox, PathBuf) {
        let source = Temp::new("src");
        fs::create_dir_all(source.0.join("src")).expect("dir");
        fs::create_dir_all(source.0.join("node_modules")).expect("dir");
        fs::write(
            source.0.join("src/main.py"),
            b"def solve():\n    return 42\n",
        )
        .expect("file");
        fs::write(source.0.join("src/util.py"), b"ANSWER = 42\n").expect("file");
        fs::write(source.0.join("README.md"), b"# example\n").expect("file");
        fs::write(source.0.join("node_modules/junk.js"), b"ignored").expect("file");
        let workspace = Temp::new("ws");
        let (sandbox, _) = Sandbox::create(&source.0, &workspace.0.join("copy")).expect("sandbox");
        let instrument = std::env::current_exe().expect("exe");
        (source, workspace, sandbox, instrument)
    }

    fn run_tool(
        sandbox: &Sandbox,
        source: &Path,
        instrument: &Path,
        name: &str,
        arguments: &str,
    ) -> ToolResult {
        let mut registry = Registry::new();
        register(&mut registry).expect("register");
        let cancel = AtomicBool::new(false);
        let mut context = ToolContext::new(sandbox, source, instrument, None, &cancel);
        let call = ToolCall {
            id: "call-1".to_string(),
            name: name.to_string(),
            arguments: arguments.to_string(),
        };
        dispatch(&registry, &mut context, &call)
    }

    #[test]
    fn listing_skips_ignored_directories_and_reports_truncation() {
        let (source, _ws, sandbox, instrument) = fixture();
        let output = run_tool(&sandbox, &source.0, &instrument, "list_files", "{}").expect("ok");
        assert!(output.text.contains("src/main.py"));
        assert!(!output.text.contains("node_modules"));
        let root = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "list_files",
            r#"{"path":""}"#,
        )
        .expect("the root");
        assert_eq!(root.text, output.text);
        let limited = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "list_files",
            r#"{"max_entries":2}"#,
        )
        .expect("ok");
        assert!(limited.text.contains("truncated at 2"));
    }

    #[test]
    fn a_directory_that_is_not_there_is_answered_with_those_that_are() {
        let (source, _ws, sandbox, instrument) = fixture();
        let asked = |path: &str| {
            let arguments = format!(r#"{{"path":"{path}","pattern":"x"}}"#);
            run_tool(&sandbox, &source.0, &instrument, "search_files", &arguments)
                .expect_err("missing")
                .message
        };
        let top = asked("tests");
        assert!(top.contains("in the workspace root are "), "{top}");
        assert!(top.contains("`src`"), "{top}");
        assert!(!top.contains("node_modules"), "{top}");
        let below = asked("src/tests");
        assert!(
            below.contains("There are no directories in `src`"),
            "{below}"
        );
    }

    #[test]
    fn reading_returns_content_and_identity_and_refuses_escapes() {
        let (source, _ws, sandbox, instrument) = fixture();
        let output = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "read_file",
            r#"{"path":"src/util.py"}"#,
        )
        .expect("ok");
        assert!(output.text.contains("ANSWER = 42"));
        let fields = crate::json::fields(&output.data).expect("data");
        assert_eq!(crate::json::u64_value(fields, "bytes"), Ok(12));

        let missing = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "read_file",
            r#"{"path":"nope.py"}"#,
        )
        .expect_err("missing");
        assert_eq!(missing.class, ErrorClass::NotFound);

        let escape = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "read_file",
            r#"{"path":"../outside"}"#,
        )
        .expect_err("escape");
        assert_eq!(escape.class, ErrorClass::Denied);
    }

    /// A live model read the first 32 KB of a file three times, because nothing told it which lines it had
    /// or how to get the others (#158).
    #[test]
    fn a_long_file_says_which_lines_were_shown_and_how_to_read_on() {
        let (source, _ws, sandbox, instrument) = fixture();
        let read = |name: &str, arguments: &str| {
            run_tool(&sandbox, &source.0, &instrument, name, arguments).expect("read")
        };
        let line = |number: usize| format!("line {number} {}\n", "é".repeat(40));
        let long: String = (1..=1000).map(line).collect();
        fs::write(sandbox.root().join("long.txt"), &long).expect("write");
        for asked in ["", r#","max_bytes":65536"#] {
            let first = read("read_file", &format!(r#"{{"path":"long.txt"{asked}}}"#)).text;
            let (body, last) = first.rsplit_once("\n[").expect("a closing line");
            assert!(first.len() <= OUTPUT_LIMIT, "{}", first.len());
            assert!(last.contains("read_file_range"), "{last}");
            let shown = body.lines().count() - 1;
            assert!(
                last.starts_with(&format!("lines 1 to {shown} of 1000 shown")),
                "{last}"
            );
            assert!(
                body.trim_end().ends_with(line(shown).trim_end()),
                "whole lines"
            );
            // The call it names shows the next line, and nothing twice.
            let on = shown + 1;
            assert!(last.contains(&format!("start_line {on},")), "{last}");
            let next = read(
                "read_file_range",
                &format!(
                    r#"{{"path":"long.txt","start_line":{on},"end_line":{}}}"#,
                    on + 9
                ),
            );
            assert!(
                next.text.starts_with(&format!("{on}: line {on} ")),
                "{}",
                next.text
            );
        }
        // A range that is longer than one read shows says where to go on.
        let wide = format!("{}\n", "x".repeat(200)).repeat(400);
        fs::write(sandbox.root().join("wide.txt"), wide).expect("write");
        let ranged = read(
            "read_file_range",
            r#"{"path":"wide.txt","start_line":1,"end_line":400}"#,
        );
        assert!(ranged.text.len() <= OUTPUT_LIMIT);
        let last = ranged.text.trim_end().lines().last().expect("lines");
        let next = ranged.text.lines().count();
        assert!(
            last.ends_with(&format!("go on with start_line {next}]")),
            "{last}"
        );
        // One line longer than a read is cut at a character, and the call still ends.
        fs::write(sandbox.root().join("one.txt"), "é".repeat(40_000)).expect("write");
        let one = read("read_file", r#"{"path":"one.txt"}"#).text;
        assert!(!one.contains('\u{fffd}'));
        assert!(
            one.contains("lines 1 to 1 of 1 shown"),
            "{}",
            &one[one.len() - 200..]
        );
    }

    #[test]
    fn a_range_is_numbered_and_a_bad_range_is_refused() {
        let (source, _ws, sandbox, instrument) = fixture();
        let output = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "read_file_range",
            r#"{"path":"src/main.py","start_line":2,"end_line":2}"#,
        )
        .expect("ok");
        assert_eq!(output.text, "2:     return 42\n[lines 2 to 2 of 2]\n");
        // Past the end is an empty page that says where the file ends, not a failure (#87).
        let past = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "read_file_range",
            r#"{"path":"src/main.py","start_line":9,"end_line":10}"#,
        )
        .expect("past the end is a successful, empty read");
        assert!(past.text.contains("end of file"), "{}", past.text);
        // A range that is backwards is still a bad request.
        let backwards = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "read_file_range",
            r#"{"path":"src/main.py","start_line":5,"end_line":2}"#,
        )
        .expect_err("end before start");
        assert_eq!(backwards.class, ErrorClass::InvalidArguments);
    }

    #[test]
    fn text_search_reports_positions_and_scanned_counts() {
        let (source, _ws, sandbox, instrument) = fixture();
        let output = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "search_text",
            r#"{"pattern":"answer"}"#,
        )
        .expect("ok");
        assert!(output.text.contains("src/util.py:1:"));
        assert!(output.text.contains("scanned 3 files"));
        let sensitive = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "search_text",
            r#"{"pattern":"answer","case_sensitive":true}"#,
        )
        .expect("ok");
        assert!(sensitive.text.contains("no match"));
        // One file is searched when one is named (live run 27 tried it four times).
        let one = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "search_text",
            r#"{"pattern":"answer","path":"src/util.py"}"#,
        )
        .expect("ok");
        assert!(one.text.contains("src/util.py:1:"), "{}", one.text);
        assert!(one.text.contains("scanned 1 files"), "{}", one.text);
    }

    #[test]
    fn file_search_matches_paths() {
        let (source, _ws, sandbox, instrument) = fixture();
        let output = run_tool(
            &sandbox,
            &source.0,
            &instrument,
            "search_files",
            r#"{"pattern":"MAIN"}"#,
        )
        .expect("ok");
        assert!(output.text.contains("src/main.py"));
        assert!(!output.text.contains("util"));
    }
}
