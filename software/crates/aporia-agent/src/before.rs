//! The project as it was before the change, to run the same command on.
//!
//! An exit status says that a program ran, not that it still prints what it should. In the field trial
//! (#155) a model replaced a floor by a rounding, printed nine values to see whether anything else had
//! changed, and wrote that all of them were right: one had gone from `1.09 seconds` to `1.1 seconds`, and
//! nothing told it. The host has the original files, so it runs the command on them too and says what
//! differs (#162).
//!
//! The copy is `before/` in the record. What must not happen is that something built from the *changed*
//! files gets into it, because then the two would agree. So:
//!
//! - it is made before the first program runs after a change, when everything a program ever wrote into the
//!   workspace was made from the original files;
//! - afterwards only files that the agent itself wrote with a tool are carried over; what programs write,
//!   the runs in the copy write there themselves;
//! - when the workspace holds a file the copy does not have, nothing is compared;
//! - where the copy could not be made at that moment, none is made later.

use crate::originals::Originals;
use aporia_sandbox::{Sandbox, is_left_out};
use aporia_store::digest::sha256_hex;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// The directory of a record that holds the copy.
pub const DIRECTORY: &str = "before";
/// In its place when there is none and must not be one.
const NONE: &str = "none";
/// The most that is copied and compared; a larger project is not held up for this.
const MAX_FILES: usize = 10_000;
const MAX_BYTES: u64 = 128 * 1024 * 1024;
/// The most entries of an installed dependency tree that are linked into the copy.
const MAX_INSTALLED: usize = 100_000;

/// The copy with the original files, brought up to date, or `None` when the workspace still has them all or
/// the copy cannot be trusted to stand for them. `written` are the paths the agent's tools wrote, and
/// `installed` the dependency directories that were copied into the workspace.
pub(crate) fn prepare(
    workspace: &Path,
    source: &Path,
    written: &[String],
    installed: &[String],
) -> Option<PathBuf> {
    let originals = Originals::of_workspace(workspace, source).ok()?;
    let project = originals.copied()?;
    let root = workspace.parent()?.join(DIRECTORY);
    if root.join(NONE).exists() {
        return None;
    }
    match bring_up_to_date(workspace, &root, &originals, project, written, installed) {
        Some(State::Ready(copy)) => Some(copy),
        Some(State::Unchanged) => None,
        None => {
            if !root.join(workspace.file_name()?).exists() {
                remove(workspace.parent()?);
            }
            None
        }
    }
}

/// What is left of the copy when a session ends: nothing if it is `over`, and otherwise what a resume needs,
/// which can link the `installed` directories again.
pub(crate) fn tidy(record: &Path, workspace: &Path, installed: &[String], over: bool) {
    let copy = record
        .join(DIRECTORY)
        .join(workspace.file_name().unwrap_or_default());
    if !copy.is_dir() {
        return;
    }
    if over {
        remove(record);
    } else if let Ok(place) = Sandbox::open(&copy) {
        for relative in installed {
            place.remove_installed(relative);
        }
    }
}

/// Remove the copy of the record at `record`, for good: a later one could hold what the changed files made.
fn remove(record: &Path) {
    let root = record.join(DIRECTORY);
    let _ = fs::remove_dir_all(&root);
    let _ = fs::create_dir_all(&root).and_then(|()| fs::write(root.join(NONE), b""));
}

enum State {
    /// The workspace has every original file.
    Unchanged,
    Ready(PathBuf),
}

fn bring_up_to_date(
    workspace: &Path,
    root: &Path,
    originals: &Originals,
    project: &BTreeMap<String, String>,
    written: &[String],
    installed: &[String],
) -> Option<State> {
    if project.len() > MAX_FILES {
        return None;
    }
    let mut left = MAX_BYTES;
    let mut changed = false;
    for (path, digest) in project {
        let file = workspace.join(path);
        left = left.checked_sub(size(&file))?;
        changed = changed || digest_of(&file).as_ref() != Some(digest);
    }
    if !changed {
        return Some(State::Unchanged);
    }
    let others = other_files(workspace, project)?;

    let copy = root.join(workspace.file_name()?);
    let first = !copy.is_dir();
    if first {
        // Under another name until it is whole: a copy cut short is not one.
        let partial = root.join("partial");
        let _ = fs::remove_dir_all(&partial);
        fs::create_dir_all(&partial).ok()?;
        carry(workspace, &partial, &others, &mut left)?;
        fs::rename(&partial, &copy).ok()?;
    }
    // The copy belongs to the programs that ran in it. A link one of them put in place of a directory must
    // not lead a write of the host's anywhere else, which is what `resolve` is for.
    let place = Sandbox::open(&copy).ok()?;
    for relative in installed {
        let (from, to) = (workspace.join(relative), place.resolve(relative).ok()?);
        if from.is_dir() && !to.exists() {
            let mut entries = MAX_INSTALLED;
            if link_tree(&from, &to, &mut entries).is_err() {
                let _ = fs::remove_dir_all(&to);
                return None;
            }
        }
    }
    for (path, digest) in project {
        let to = place.resolve(path).ok()?;
        if digest_of(&to).as_ref() == Some(digest) {
            continue;
        }
        put(&to, &originals.read(path).ok()??, &workspace.join(path))?;
    }
    if !first {
        let written: BTreeSet<String> = written
            .iter()
            .map(|path| crate::check::workspace_path(path))
            .filter(|path| !project.contains_key(path))
            .collect();
        for path in &written {
            let to = place.resolve(path).ok()?;
            if others.contains(path) {
                carry(
                    workspace,
                    place.root(),
                    &BTreeSet::from([path.clone()]),
                    &mut left,
                )?;
            } else if is_file(&to) {
                fs::remove_file(&to).ok()?;
            }
        }
    }
    others
        .iter()
        .all(|path| is_file(&place.root().join(path)))
        .then(|| State::Ready(place.root().to_path_buf()))
}

/// The files of the workspace that the project did not have, without what is never project content.
fn other_files(workspace: &Path, project: &BTreeMap<String, String>) -> Option<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    let mut seen = 0;
    let mut open = vec![workspace.to_path_buf()];
    while let Some(directory) = open.pop() {
        for entry in fs::read_dir(&directory).ok()? {
            let path = entry.ok()?.path();
            seen += 1;
            if seen > 2 * MAX_FILES {
                return None;
            }
            let kind = fs::symlink_metadata(&path).ok()?.file_type();
            if kind.is_dir() && !is_left_out(&path) {
                open.push(path);
            } else if kind.is_file() {
                let relative = path.strip_prefix(workspace).ok()?;
                let relative = relative.to_str()?.replace('\\', "/");
                if !project.contains_key(&relative) {
                    found.insert(relative);
                }
            }
        }
    }
    Some(found)
}

/// Copy `paths` as they are in `from`.
fn carry(from: &Path, to: &Path, paths: &BTreeSet<String>, left: &mut u64) -> Option<()> {
    for path in paths {
        let file = from.join(path);
        *left = left.checked_sub(size(&file))?;
        put(&to.join(path), &fs::read(&file).ok()?, &file)?;
    }
    Some(())
}

/// Write `bytes` to `to`, with the permissions `like` has.
fn put(to: &Path, bytes: &[u8], like: &Path) -> Option<()> {
    fs::create_dir_all(to.parent()?).ok()?;
    fs::write(to, bytes).ok()?;
    if let Ok(metadata) = fs::metadata(like) {
        let _ = fs::set_permissions(to, metadata.permissions());
    }
    Some(())
}

/// An installed tree is large and is not written to, so its files are linked and not copied.
fn link_tree(from: &Path, to: &Path, entries: &mut usize) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        *entries = entries
            .checked_sub(1)
            .ok_or_else(|| std::io::Error::other("too many installed files"))?;
        let (path, place) = (entry.path(), to.join(entry.file_name()));
        let kind = entry.file_type()?;
        if kind.is_dir() {
            link_tree(&path, &place, entries)?;
        } else if kind.is_symlink() {
            relink(&fs::read_link(&path)?, &place)?;
        } else if kind.is_file() {
            fs::hard_link(&path, &place).or_else(|_| fs::copy(&path, &place).map(|_| ()))?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn relink(target: &Path, place: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, place)
}

#[cfg(not(unix))]
fn relink(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::Error::other("links are not made here"))
}

fn is_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file())
}

fn size(path: &Path) -> u64 {
    fs::symlink_metadata(path).map_or(0, |metadata| metadata.len())
}

/// Of a file only: a program can leave a pipe under any name, and reading one waits for ever.
fn digest_of(path: &Path) -> Option<String> {
    if !is_file(path) {
        return None;
    }
    fs::read(path).ok().map(|bytes| sha256_hex(&bytes))
}
