//! One complete copy of the project, or a named refusal.
//!
//! The copy is the isolation boundary this slice can actually guarantee: the source is read and
//! never written, and every regular file that is project content arrives with a digest. Caches,
//! version-control data and build output are omitted. A link that stays inside the project is a link in
//! the copy. What cannot be copied faithfully -- a link that leaves the project, a socket, a file past the
//! limit -- is left out and named in the report, so that nobody takes the copy for the whole project. So is
//! a file that holds credentials, unless the person asked for it by name ([`crate::credentials`]), and what the
//! project itself says must stay out ([`crate::ignore`]).

use crate::credentials::holds_credentials;
use crate::ignore::{IGNORE_FILE, IgnoreList};
use crate::path::{PathError, canonical_ish, resolve};
use aporia_store::digest::sha256_hex;
use std::fs;
use std::path::{Path, PathBuf};

/// Directory names that are never project content, at any depth.
const ALWAYS_LEFT_OUT: &[&str] = &[
    ".git",
    "node_modules",
    ".venv",
    ".tox",
    ".nox",
    "__pycache__",
    ".mypy_cache",
    ".pytest_cache",
    ".ruff_cache",
    // Lean: what Lake built and the packages it fetched.
    ".lake",
    ".aporia",
    ".aporia-investigations",
    ".scratch",
    ".bootstrap",
];

/// Whether the directory (or the link in place of one) at `path` is a cache, an environment, build output
/// or version-control data, and not project content.
///
/// The inspection and the tools ask the same question, so what a model is told describes the tree it can
/// read and run. A name that people also give to source is judged by what is there: `target` is build
/// output beside a manifest that produces one or when the tool that made it marked it, and any directory
/// with a `pyvenv.cfg` is a virtual environment, whatever it is called.
#[must_use]
pub fn is_left_out(path: &Path) -> bool {
    let Some(name) = path.file_name().map(|name| name.to_string_lossy()) else {
        return false;
    };
    if ALWAYS_LEFT_OUT.contains(&name.as_ref()) || path.join("pyvenv.cfg").is_file() {
        return true;
    }
    name == "target"
        && (path.join("CACHEDIR.TAG").is_file()
            || path.parent().is_some_and(|parent| {
                ["Cargo.toml", "pom.xml", "build.sbt"]
                    .iter()
                    .any(|manifest| parent.join(manifest).is_file())
            }))
}

/// How much may be copied. The defaults are the slice's limits, not a claim that larger projects
/// are unsupported; a refusal names the number so the user can decide what to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyLimits {
    pub max_files: usize,
    pub max_bytes: u64,
    pub max_file_bytes: u64,
}

impl Default for CopyLimits {
    fn default() -> Self {
        Self {
            max_files: 20_000,
            max_bytes: 512 * 1024 * 1024,
            max_file_bytes: 64 * 1024 * 1024,
        }
    }
}

/// One regular file in the copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRecord {
    /// Relative to the workspace, with `/` separators on every platform.
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

/// What the copy contains and what it deliberately did not copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyReport {
    pub files: Vec<FileRecord>,
    /// Directories that are not project content.
    pub ignored: Vec<String>,
    /// Project content the copy does not have, with the reason.
    pub left_out: Vec<LeftOut>,
    pub total_bytes: u64,
}

/// One entry of the project that is not in the copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub path: String,
    pub reason: String,
}

/// Why the source could not become a workspace.
#[derive(Debug)]
pub enum SandboxError {
    /// The project's own list of what stays out cannot be read or understood.
    IgnoreList(String),
    SourceMissing(PathBuf),
    NotADirectory(PathBuf),
    WorkspaceExists(PathBuf),
    Overlap {
        source: PathBuf,
        workspace: PathBuf,
    },
    /// The person asked for a file by name that the project does not have.
    NoSuchFile(String),
    TooManyFiles {
        found: usize,
        limit: usize,
    },
    TooManyBytes {
        found: u64,
        limit: u64,
    },
    Io {
        path: PathBuf,
        action: &'static str,
        source: std::io::Error,
    },
}

impl std::fmt::Display for SandboxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourceMissing(path) => write!(f, "the source {} does not exist", path.display()),
            Self::NotADirectory(path) => {
                write!(f, "the source {} is not a directory", path.display())
            }
            Self::WorkspaceExists(path) => write!(
                f,
                "the workspace {} already exists; an investigation never overwrites one",
                path.display()
            ),
            Self::Overlap { source, workspace } => write!(
                f,
                "the workspace {} and the source {} overlap",
                workspace.display(),
                source.display()
            ),
            Self::NoSuchFile(name) => write!(
                f,
                "`{name}` is to be included, and the project has no such file; the name is relative to the project"
            ),
            Self::IgnoreList(reason) => write!(f, "{reason}"),
            Self::TooManyFiles { found, limit } => write!(
                f,
                "the source has at least {found} files; the copy limit is {limit}"
            ),
            Self::TooManyBytes { found, limit } => write!(
                f,
                "the source needs at least {found} bytes; the copy limit is {limit}"
            ),
            Self::Io {
                path,
                action,
                source,
            } => write!(f, "cannot {action} {}: {source}", path.display()),
        }
    }
}

impl std::error::Error for SandboxError {}

/// A workspace that tools may read and write, and nothing outside it.
#[derive(Clone, Debug)]
pub struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    /// Copy `source` into a new `workspace`. The source is only read.
    pub fn create(source: &Path, workspace: &Path) -> Result<(Self, CopyReport), SandboxError> {
        Self::create_with_limits(source, workspace, CopyLimits::default())
    }

    /// The same copy with the files named in `include`, relative to `source`, although they hold credentials.
    ///
    /// # Errors
    /// As [`Self::create`], and when the project has no file of such a name.
    pub fn create_including(
        source: &Path,
        workspace: &Path,
        include: &[String],
    ) -> Result<(Self, CopyReport), SandboxError> {
        Self::create_chosen(source, workspace, CopyLimits::default(), include)
    }

    /// Reopen an existing workspace without copying anything. A resume continues in the copy the
    /// previous process left behind, edits and all; making a fresh copy would discard the work.
    pub fn open(workspace: &Path) -> Result<Self, SandboxError> {
        let canonical = workspace.canonicalize().map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                SandboxError::SourceMissing(workspace.to_path_buf())
            } else {
                SandboxError::Io {
                    path: workspace.to_path_buf(),
                    action: "resolve the workspace",
                    source: error,
                }
            }
        })?;
        if !canonical.is_dir() {
            return Err(SandboxError::NotADirectory(workspace.to_path_buf()));
        }
        Ok(Self { root: canonical })
    }

    /// The same copy with explicit limits, for tests and for a caller with a different budget.
    pub fn create_with_limits(
        source: &Path,
        workspace: &Path,
        limits: CopyLimits,
    ) -> Result<(Self, CopyReport), SandboxError> {
        Self::create_chosen(source, workspace, limits, &[])
    }

    fn create_chosen(
        source: &Path,
        workspace: &Path,
        limits: CopyLimits,
        include: &[String],
    ) -> Result<(Self, CopyReport), SandboxError> {
        let source_canonical = source.canonicalize().map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                SandboxError::SourceMissing(source.to_path_buf())
            } else {
                SandboxError::Io {
                    path: source.to_path_buf(),
                    action: "resolve the source",
                    source: error,
                }
            }
        })?;
        if !source_canonical.is_dir() {
            return Err(SandboxError::NotADirectory(source.to_path_buf()));
        }

        let workspace_near = canonical_ish(workspace).map_err(|error| SandboxError::Io {
            path: workspace.to_path_buf(),
            action: "resolve the workspace",
            source: std::io::Error::other(error.to_string()),
        })?;
        // A workspace inside the source is usually a recursive copy waiting to happen. The one
        // exception is a workspace under an ignored directory (the default `.aporia/investigations`):
        // the copy skips that directory by name, so the workspace cannot contain itself.
        let inside_ignored = workspace_near
            .strip_prefix(&source_canonical)
            .ok()
            .and_then(|relative| relative.components().next())
            .is_some_and(|first| is_left_out(&source_canonical.join(first)));
        if source_canonical.starts_with(&workspace_near)
            || (workspace_near.starts_with(&source_canonical) && !inside_ignored)
        {
            return Err(SandboxError::Overlap {
                source: source_canonical,
                workspace: workspace_near,
            });
        }
        if workspace.exists() {
            return Err(SandboxError::WorkspaceExists(workspace.to_path_buf()));
        }
        let ignore = IgnoreList::of(&source_canonical).map_err(SandboxError::IgnoreList)?;

        fs::create_dir_all(workspace).map_err(|error| SandboxError::Io {
            path: workspace.to_path_buf(),
            action: "create the workspace",
            source: error,
        })?;
        let canonical = workspace.canonicalize().map_err(|error| SandboxError::Io {
            path: workspace.to_path_buf(),
            action: "resolve the created workspace",
            source: error,
        })?;

        let mut copier = Copier {
            root: source_canonical.clone(),
            limits,
            include: include.iter().map(|name| plain(name)).collect(),
            ignore,
            seen: Vec::new(),
            report: CopyReport {
                files: Vec::new(),
                ignored: Vec::new(),
                left_out: Vec::new(),
                total_bytes: 0,
            },
        };
        let copied = copier
            .copy_dir(&source_canonical, &canonical, Path::new(""))
            .and_then(|()| copier.every_wanted_file_is_there());
        if let Err(error) = copied {
            // A failed copy must not leave a directory that looks like a workspace.
            let _ = fs::remove_dir_all(&canonical);
            return Err(error);
        }
        copier.mention_the_list();
        Ok((Self { root: canonical }, copier.report))
    }

    /// The canonical workspace root. Commands run here; tools resolve here.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolve a name inside the workspace, refusing anything that leaves it.
    pub fn resolve(&self, relative: &str) -> Result<PathBuf, PathError> {
        resolve(&self.root, relative)
    }
}

/// The size of a copied directory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    pub files: usize,
    pub bytes: u64,
}

/// How much of an installed dependency tree may be copied: many small files are normal there.
const INSTALLED_FILES: usize = 400_000;
const INSTALLED_BYTES: u64 = 4 * 1024 * 1024 * 1024;

impl Sandbox {
    /// Copy an installed dependency directory (`node_modules`), `relative` to `source`, to the same place in
    /// the workspace. Nothing is left out by name and no digest is taken: this is not project content.
    /// A link is kept when it leads into the project, so a package of the same repository is the
    /// workspace's own; any other link is dropped. Whatever was copied is removed again on an error.
    ///
    /// # Errors
    /// The directory is too large, or could not be copied.
    pub fn copy_installed(&self, source: &Path, relative: &str) -> Result<Tree, SandboxError> {
        let failed = |path: &Path, action: &'static str, source: std::io::Error| SandboxError::Io {
            path: path.to_path_buf(),
            action,
            source,
        };
        let root = source
            .canonicalize()
            .map_err(|error| failed(source, "resolve the source", error))?;
        let from = root.join(relative);
        let real = from
            .canonicalize()
            .map_err(|error| failed(&from, "resolve a directory", error))?;
        if !real.starts_with(&root) {
            return Err(failed(
                &from,
                "copy a directory",
                std::io::Error::other("it is a link out of the project"),
            ));
        }
        let destination = self.installed_place(relative).ok_or_else(|| {
            failed(
                &self.root.join(relative),
                "copy a directory",
                std::io::Error::other("its place is not in the workspace"),
            )
        })?;
        // Under another name until it is complete, so that a copy cut short is never taken for the whole one.
        // Beside its place, because the links in it are relative.
        let mut name = std::ffi::OsString::from(".aporia-partial-");
        name.push(destination.file_name().unwrap_or_default());
        let partial = destination.with_file_name(name);
        let _ = fs::remove_dir_all(&partial);
        let mut tree = Tree::default();
        let result =
            copy_tree(&root, &from, &partial, Path::new(relative), &mut tree).and_then(|()| {
                fs::rename(&partial, &destination)
                    .map_err(|error| failed(&destination, "put a directory in place", error))
            });
        if result.is_err() {
            let _ = fs::remove_dir_all(&partial);
        }
        result.map(|()| tree)
    }

    /// Where `relative` is in the workspace, when its parent really is there. A program that ran could have
    /// put a link in place of the parent, and copying or removing through it would reach outside.
    fn installed_place(&self, relative: &str) -> Option<PathBuf> {
        let place = self.root.join(relative);
        let parent = place.parent()?.canonicalize().ok()?;
        parent
            .starts_with(self.root.canonicalize().ok()?)
            .then(|| parent.join(place.file_name().unwrap_or_default()))
    }

    /// Whether the directory is there already.
    #[must_use]
    pub fn has_installed(&self, relative: &str) -> bool {
        self.installed_place(relative)
            .is_some_and(|place| fs::symlink_metadata(place).is_ok())
    }

    /// Remove what [`Self::copy_installed`] made.
    pub fn remove_installed(&self, relative: &str) {
        // On a link this fails and removes nothing, which is right.
        if let Some(place) = self.installed_place(relative) {
            let _ = fs::remove_dir_all(place);
        }
    }
}

fn copy_tree(
    root: &Path,
    from: &Path,
    to: &Path,
    relative: &Path,
    tree: &mut Tree,
) -> Result<(), SandboxError> {
    let failed = |path: &Path, action: &'static str, source: std::io::Error| SandboxError::Io {
        path: path.to_path_buf(),
        action,
        source,
    };
    fs::create_dir_all(to).map_err(|error| failed(to, "create a directory", error))?;
    let entries = fs::read_dir(from).map_err(|error| failed(from, "read a directory", error))?;
    for entry in entries {
        let entry = entry.map_err(|error| failed(from, "read a directory entry", error))?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        let metadata = fs::symlink_metadata(&source)
            .map_err(|error| failed(&source, "read metadata", error))?;
        if is_reparse_point(&metadata) || metadata.file_type().is_symlink() {
            if let Some((link, directory)) = inner_link(root, &source, relative) {
                let _ = make_link(&link, &target, directory);
            }
        } else if metadata.is_dir() {
            copy_tree(
                root,
                &source,
                &target,
                &relative.join(entry.file_name()),
                tree,
            )?;
        } else if metadata.is_file() {
            tree.files += 1;
            tree.bytes = tree.bytes.saturating_add(metadata.len());
            if tree.files > INSTALLED_FILES {
                return Err(SandboxError::TooManyFiles {
                    found: tree.files,
                    limit: INSTALLED_FILES,
                });
            }
            if tree.bytes > INSTALLED_BYTES {
                return Err(SandboxError::TooManyBytes {
                    found: tree.bytes,
                    limit: INSTALLED_BYTES,
                });
            }
            fs::copy(&source, &target).map_err(|error| failed(&source, "copy a file", error))?;
        }
    }
    Ok(())
}

/// Where the link at `source` leads, written from `directory` (the one that holds it, relative to the
/// project), and whether that is a directory. `None` when it leaves the project or leads nowhere.
fn inner_link(root: &Path, source: &Path, directory: &Path) -> Option<(PathBuf, bool)> {
    let target = source.canonicalize().ok()?;
    let inside = target.strip_prefix(root).ok()?;
    let mut link = PathBuf::new();
    for _ in directory.components() {
        link.push("..");
    }
    link.push(inside);
    if link.as_os_str().is_empty() {
        link.push(".");
    }
    Some((link, target.is_dir()))
}

struct Copier {
    root: PathBuf,
    limits: CopyLimits,
    /// Files to copy although they hold credentials, with `/` separators.
    include: Vec<String>,
    ignore: IgnoreList,
    /// What was come across and whether it is a directory, to tell which lines of the list name nothing.
    seen: Vec<(String, bool)>,
    report: CopyReport,
}

impl Copier {
    fn copy_dir(
        &mut self,
        source: &Path,
        destination: &Path,
        relative: &Path,
    ) -> Result<(), SandboxError> {
        let entries = fs::read_dir(source).map_err(|error| SandboxError::Io {
            path: source.to_path_buf(),
            action: "read a directory",
            source: error,
        })?;
        let mut entries: Vec<fs::DirEntry> =
            entries
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| SandboxError::Io {
                    path: source.to_path_buf(),
                    action: "read a directory entry",
                    source: error,
                })?;
        entries.sort_by_key(fs::DirEntry::file_name);

        for entry in entries {
            let name = entry.file_name();
            let child_relative = relative.join(&name);
            let child_source = entry.path();
            let child_destination = destination.join(&name);
            let display = display_path(&child_relative);
            let metadata =
                fs::symlink_metadata(&child_source).map_err(|error| SandboxError::Io {
                    path: child_source.clone(),
                    action: "read metadata",
                    source: error,
                })?;
            let file_type = metadata.file_type();
            let is_link = is_reparse_point(&metadata) || file_type.is_symlink();
            if (is_link || file_type.is_dir()) && is_left_out(&child_source) {
                self.report.ignored.push(display);
                continue;
            }
            let ignored = self.is_ignored(&display, file_type.is_dir());
            if display == IGNORE_FILE {
                continue;
            }
            if ignored {
                self.report.left_out.push(LeftOut {
                    path: display,
                    reason: format!("the project's {IGNORE_FILE} names it"),
                });
                continue;
            }
            if !file_type.is_dir()
                && !self.include.contains(&display)
                && let Some(what) = holds_credentials(&child_source)
            {
                self.report.left_out.push(LeftOut {
                    path: display,
                    reason: format!("it holds {what}; --include-file puts it in the copy"),
                });
                continue;
            }
            if is_link {
                if let Err(reason) = self.copy_link(&child_source, &child_destination, relative) {
                    self.report.left_out.push(LeftOut {
                        path: display,
                        reason,
                    });
                }
                continue;
            }
            if file_type.is_dir() {
                fs::create_dir_all(&child_destination).map_err(|error| SandboxError::Io {
                    path: child_destination.clone(),
                    action: "create a directory",
                    source: error,
                })?;
                self.copy_dir(&child_source, &child_destination, &child_relative)?;
                continue;
            }
            if !file_type.is_file() {
                self.report.left_out.push(LeftOut {
                    path: display,
                    reason: "it is not a regular file".to_string(),
                });
                continue;
            }

            self.copy_file(&child_source, &child_destination, display, &metadata)?;
        }
        Ok(())
    }

    /// Whether the project's list names it and the person did not ask for it, or for something in it.
    fn is_ignored(&mut self, path: &str, is_directory: bool) -> bool {
        if self.ignore.exists() {
            self.seen.push((path.to_string(), is_directory));
        }
        // The list itself is spoken of at the end.
        if path == IGNORE_FILE || self.ignore.names(path, is_directory).is_none() {
            return false;
        }
        let inside = format!("{path}/");
        !self
            .include
            .iter()
            .any(|name| name == path || (is_directory && name.starts_with(&inside)))
    }

    /// Say that there is a list, and which lines of it name nothing: a mistyped name there is a leak.
    fn mention_the_list(&mut self) {
        if !self.ignore.exists() {
            return;
        }
        let idle = self.ignore.idle(self.seen.iter());
        let mut reason = "it says what else stays out".to_string();
        if !idle.is_empty() {
            reason.push_str("; nothing was found for ");
            reason.push_str(&idle.join(", "));
        }
        self.report.left_out.insert(
            0,
            LeftOut {
                path: IGNORE_FILE.to_string(),
                reason,
            },
        );
    }

    fn every_wanted_file_is_there(&self) -> Result<(), SandboxError> {
        let copied = |name: &String| self.report.files.iter().any(|file| file.path == *name);
        match self.include.iter().find(|name| !copied(name)) {
            Some(missing) => Err(SandboxError::NoSuchFile(missing.clone())),
            None => Ok(()),
        }
    }

    /// Make the same link in the copy, when what it stands for is in the copy too. The link is written anew
    /// from where its target really is, so no spelling of it can lead out of the workspace. `directory` is
    /// the one holding the link, relative to the project.
    fn copy_link(&self, source: &Path, destination: &Path, directory: &Path) -> Result<(), String> {
        let target = source
            .canonicalize()
            .map_err(|_| "it is a link to something that does not exist".to_string())?;
        let inside = target
            .strip_prefix(&self.root)
            .map_err(|_| "it is a link out of the project".to_string())?;
        let mut ancestor = self.root.clone();
        for part in inside.components() {
            ancestor.push(part);
            if is_left_out(&ancestor) {
                return Err("it is a link into a directory that is not copied".to_string());
            }
        }
        let place = display_path(inside);
        if self.ignore.names(&place, target.is_dir()).is_some() && !self.include.contains(&place) {
            return Err(format!("it is a link to what {IGNORE_FILE} names"));
        }
        if target.is_file()
            && let Some(what) = holds_credentials(&target)
            && !self.include.contains(&place)
        {
            return Err(format!("it is a link to a file that holds {what}"));
        }
        let (link, is_directory) = inner_link(&self.root, source, directory)
            .ok_or_else(|| "it is a link to something that does not exist".to_string())?;
        make_link(&link, destination, is_directory)
            .map_err(|error| format!("this machine would not make a link: {error}"))
    }

    fn copy_file(
        &mut self,
        source: &Path,
        destination: &Path,
        display: String,
        metadata: &fs::Metadata,
    ) -> Result<(), SandboxError> {
        let bytes = metadata.len();
        if bytes > self.limits.max_file_bytes {
            self.report.left_out.push(LeftOut {
                path: display,
                reason: format!(
                    "it is {bytes} bytes, and one copied file may be at most {}",
                    self.limits.max_file_bytes
                ),
            });
            return Ok(());
        }
        let found = self.report.files.len() + 1;
        if found > self.limits.max_files {
            return Err(SandboxError::TooManyFiles {
                found,
                limit: self.limits.max_files,
            });
        }
        let total = self.report.total_bytes.saturating_add(bytes);
        if total > self.limits.max_bytes {
            return Err(SandboxError::TooManyBytes {
                found: total,
                limit: self.limits.max_bytes,
            });
        }

        let contents = fs::read(source).map_err(|error| SandboxError::Io {
            path: source.to_path_buf(),
            action: "read a file",
            source: error,
        })?;
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| SandboxError::Io {
                path: parent.to_path_buf(),
                action: "create a parent directory",
                source: error,
            })?;
        }
        fs::write(destination, &contents).map_err(|error| SandboxError::Io {
            path: destination.to_path_buf(),
            action: "write a file",
            source: error,
        })?;
        fs::set_permissions(destination, metadata.permissions()).map_err(|error| {
            SandboxError::Io {
                path: destination.to_path_buf(),
                action: "copy file permissions",
                source: error,
            }
        })?;
        self.report.total_bytes += contents.len() as u64;
        self.report.files.push(FileRecord {
            path: display,
            bytes: contents.len() as u64,
            sha256: sha256_hex(&contents),
        });
        Ok(())
    }
}

/// A name as a person types it, in the form of [`display_path`].
fn plain(name: &str) -> String {
    let name = name.replace('\\', "/");
    name.strip_prefix("./").unwrap_or(&name).to_string()
}

fn display_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

#[cfg(unix)]
fn make_link(target: &Path, link: &Path, _directory: bool) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn make_link(target: &Path, link: &Path, directory: bool) -> std::io::Result<()> {
    if directory {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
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
