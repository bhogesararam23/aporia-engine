//! What a developer installed for this project, and how the programs of an investigation get it.
//!
//! The copy leaves out virtual environments and `node_modules`, and the view shows nothing of the home
//! directory. Without this module a project with dependencies could not run its own tests, or worse, ran
//! them against whatever the machine happens to have. Everything here is found by looking at the project
//! and the machine, is only ever read, and is told to the person before they approve anything:
//!
//! * a **Python environment** stays where it is, readable, first on `PATH`. A package installed from the
//!   project itself (`pip install -e .`) points at the original source, so `PYTHONPATH` names the same
//!   directories in the workspace: what is measured has to be the copy the agent changes;
//! * each **`node_modules`** is copied into the workspace, because Node.js looks for it beside the code and
//!   because tools write caches into it;
//! * the **packages of a Lean project** (`.lake/packages`, Mathlib for example) stay where they are, readable;
//! * **crates and Go modules already downloaded** are readable, and nothing else of the cargo home, which
//!   holds credentials.

use aporia_sandbox::{CopyReport, readable_system_directories};
use aporia_store::Json;
use std::path::{Path, PathBuf};

/// What was found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dependencies {
    python: Option<PythonEnvironment>,
    /// The `node_modules` directories of the project, relative to it.
    node: Vec<String>,
    /// The registry of the cargo home, when the project has a `Cargo.toml`.
    cargo_registry: Option<PathBuf>,
    /// Go's download cache, when the project has a `go.mod`.
    go_downloads: Option<PathBuf>,
    /// The packages Lake fetched, where they are.
    lake: Vec<PathBuf>,
    /// What the project asks for and nobody installed, one sentence each.
    missing: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PythonEnvironment {
    root: PathBuf,
    /// The interpreter the environment was made from, where the system directories do not hold it.
    base: Vec<PathBuf>,
    /// Directories of the project that the environment imports from, relative to the project.
    editable: Vec<PathBuf>,
}

/// The directory of an environment that holds its programs.
const PROGRAMS: &str = if cfg!(windows) { "Scripts" } else { "bin" };

impl Dependencies {
    /// Look for what `source` needs. `copy` says what the project holds and what was not copied;
    /// `variable` reads the environment of this process.
    #[must_use]
    pub fn find(
        source: &Path,
        copy: &CopyReport,
        variable: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let Ok(source) = source.canonicalize() else {
            return Self::default();
        };
        let home = variable("HOME")
            .or_else(|| variable("USERPROFILE"))
            .map(PathBuf::from);
        let has = |name: &str| {
            copy.files
                .iter()
                .any(|file| file.path.rsplit('/').next() == Some(name))
        };
        let modules: Vec<&String> = copy
            .ignored
            .iter()
            .filter(|path| {
                path.rsplit('/').next() == Some("node_modules") && source.join(path).is_dir()
            })
            .collect();
        // It can be a link the project came with, and that must not bring in whatever it leads to.
        let inside = |path: &str| {
            source
                .join(path)
                .canonicalize()
                .is_ok_and(|real| real.starts_with(&source))
        };
        let mut found = Self {
            python: environment_root(&source, copy, variable("VIRTUAL_ENV").as_deref())
                .map(|root| PythonEnvironment::read(root, &source, home.as_deref())),
            node: modules
                .iter()
                .filter(|path| inside(path))
                .map(ToString::to_string)
                .collect(),
            ..Self::default()
        };
        for path in &copy.ignored {
            if path.rsplit('/').next() == Some(".lake") && inside(path) {
                let packages = source.join(path).join("packages");
                found.lake.extend(packages.canonicalize().ok());
            }
        }
        if has("Cargo.toml") {
            found.cargo_registry = variable("CARGO_HOME")
                .map(PathBuf::from)
                .or_else(|| home.as_ref().map(|home| home.join(".cargo")))
                .map(|cargo| cargo.join("registry"))
                .filter(|registry| registry.join("cache").is_dir());
        }
        if has("go.mod") {
            found.go_downloads = variable("GOMODCACHE")
                .map(PathBuf::from)
                .or_else(|| variable("GOPATH").map(|path| PathBuf::from(path).join("pkg/mod")))
                .or_else(|| home.as_ref().map(|home| home.join("go/pkg/mod")))
                .map(|modules| modules.join("cache/download"))
                .filter(|downloads| downloads.is_dir());
        }
        if found.python.is_none() && (has("pyproject.toml") || has("requirements.txt")) {
            found.missing.push(
                "The project has a Python manifest and no virtual environment was found, so Python programs see the packages of this machine.".to_string(),
            );
        }
        for path in modules.iter().filter(|path| !inside(path)) {
            found.missing.push(format!(
                "`{path}` is a link out of the project and was not copied."
            ));
        }
        let packages = node_packages(&source);
        if modules.is_empty() && !packages.is_empty() {
            const NAMED: usize = 6;
            let named: Vec<String> = packages
                .iter()
                .take(NAMED)
                .map(|name| format!("`{name}`"))
                .collect();
            found.missing.push(format!(
                "There is no `node_modules`, so what `package.json` names is not installed: {}{}.",
                named.join(", "),
                if packages.len() > NAMED {
                    format!(" and {} more", packages.len() - NAMED)
                } else {
                    String::new()
                }
            ));
        }
        found
    }

    /// The paths a program has to be able to read, besides the workspace.
    #[must_use]
    pub fn read_only(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Some(python) = &self.python {
            paths.push(python.root.clone());
            paths.extend(python.base.iter().cloned());
        }
        if let Some(registry) = &self.cargo_registry {
            // Not the whole registry: `src` is where cargo unpacks, and it unpacks into its own.
            paths.extend(
                ["cache", "index"]
                    .iter()
                    .map(|name| registry.join(name))
                    .filter(|path| path.is_dir()),
            );
        }
        paths.extend(self.go_downloads.iter().cloned());
        paths.extend(self.lake.iter().cloned());
        paths
    }

    /// The `node_modules` directories to copy into the workspace, relative to the project.
    #[must_use]
    pub fn to_copy(&self) -> &[String] {
        &self.node
    }

    /// Put into the private home what a tool looks for there. The programs of the session write to that home,
    /// so a link one of them put in place of a directory is not followed: it could lead anywhere.
    ///
    /// # Errors
    /// A directory or a link could not be made.
    pub fn furnish(&self, private_home: &Path) -> std::io::Result<()> {
        #[cfg(unix)]
        if let Some(registry) = &self.cargo_registry {
            let mut own = private_home.to_path_buf();
            for part in [".cargo", "registry"] {
                own.push(part);
                match std::fs::symlink_metadata(&own) {
                    Ok(known) if known.is_dir() => {}
                    Ok(_) => return Ok(()),
                    Err(_) => std::fs::create_dir(&own)?,
                }
            }
            for name in ["cache", "index"] {
                let (real, link) = (registry.join(name), own.join(name));
                if real.is_dir() && std::fs::symlink_metadata(&link).is_err() {
                    std::os::unix::fs::symlink(real, link)?;
                }
            }
        }
        let _ = private_home;
        Ok(())
    }

    /// The variables a program is started with. `workspace` is the copy, `path` the `PATH` this process
    /// has, and `offline` whether the program will have no network.
    #[must_use]
    pub fn environment(
        &self,
        workspace: &Path,
        path: Option<&std::ffi::OsStr>,
        offline: bool,
    ) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut set = |name: &str, value: String| out.push((name.to_string(), value));
        if let Some(python) = &self.python {
            let programs = python.root.join(PROGRAMS);
            let rest = path.map(std::env::split_paths).into_iter().flatten();
            if let Ok(joined) = std::env::join_paths(std::iter::once(programs).chain(rest)) {
                set("PATH", joined.to_string_lossy().into_owned());
            }
            set("VIRTUAL_ENV", python.root.to_string_lossy().into_owned());
            let here = python
                .editable
                .iter()
                .map(|relative| workspace.join(relative));
            if let Ok(joined) = std::env::join_paths(here)
                && !joined.is_empty()
            {
                set("PYTHONPATH", joined.to_string_lossy().into_owned());
            }
        }
        if self.cargo_registry.is_some() && offline {
            // Without a lock file cargo asks the index first, and that is a failure when it cannot.
            set("CARGO_NET_OFFLINE", "true".to_string());
        }
        if let Some(downloads) = &self.go_downloads {
            let local = format!("file://{}", downloads.to_string_lossy().replace('\\', "/"));
            set(
                "GOPROXY",
                if offline {
                    local
                } else {
                    format!("{local},https://proxy.golang.org,direct")
                },
            );
            if offline {
                set("GOTOOLCHAIN", "local".to_string());
            }
        }
        out
    }

    /// One sentence for each thing a program gets or lacks. Empty when there is nothing to say.
    #[must_use]
    pub fn sentences(&self) -> Vec<String> {
        let mut said = Vec::new();
        if let Some(python) = &self.python {
            said.push(format!(
                "Python programs use the project's environment `{}`, which they can read and not change.",
                python.root.display()
            ));
        }
        if !self.node.is_empty() {
            said.push(format!(
                "Programs get a copy of {}.",
                self.node
                    .iter()
                    .map(|path| format!("`{path}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if let Some(registry) = &self.cargo_registry {
            said.push(format!(
                "Programs can read the crates already downloaded to `{}`.",
                registry.display()
            ));
        }
        if let Some(downloads) = &self.go_downloads {
            said.push(format!(
                "Programs can read the Go modules already downloaded to `{}`.",
                downloads.display()
            ));
        }
        for packages in &self.lake {
            said.push(format!(
                "Programs can read the packages that Lake fetched to `{}`.",
                packages.display()
            ));
        }
        said.extend(self.missing.iter().cloned());
        said.iter()
            .map(|text| crate::text::one_line(text))
            .collect()
    }

    /// The sentences as the approval prompt carries them.
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::Arr(self.sentences().iter().map(Json::text).collect())
    }
}

/// The virtual environment to use: the one this shell activated, else the project's own. Of several, the
/// usual names at the top of the project win; a single one anywhere is taken; otherwise there is no telling.
fn environment_root(source: &Path, copy: &CopyReport, activated: Option<&str>) -> Option<PathBuf> {
    let environment = |path: PathBuf| {
        path.canonicalize()
            .ok()
            .filter(|root| root.join("pyvenv.cfg").is_file())
    };
    if let Some(root) = activated.and_then(|path| environment(PathBuf::from(path))) {
        return Some(root);
    }
    let own: Vec<&String> = copy
        .ignored
        .iter()
        .filter(|path| source.join(path).join("pyvenv.cfg").is_file())
        .collect();
    let chosen = [".venv", "venv", "env"]
        .iter()
        .find(|name| own.iter().any(|path| path == *name))
        .map(|name| (*name).to_string())
        .or_else(|| (own.len() == 1).then(|| own[0].clone()))?;
    environment(source.join(chosen))
}

impl PythonEnvironment {
    fn read(root: PathBuf, source: &Path, home: Option<&Path>) -> Self {
        Self {
            base: base_interpreter(&root, home),
            editable: editable_directories(&root, source),
            root,
        }
    }
}

/// The installation the environment's interpreter links into, when a program could not read it anyway:
/// a version manager keeps its interpreters in the home directory. Both the path as written and where it
/// leads, because a manager puts a link with the short version in between.
///
/// The environment can be the project's, so what it says is not trusted: a `pyvenv.cfg` that names a
/// directory of documents must not make that directory readable. Only a Python installation is.
fn base_interpreter(root: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let written = std::fs::read_to_string(root.join("pyvenv.cfg"))
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let (key, value) = line.split_once('=')?;
                (key.trim() == "home").then(|| PathBuf::from(value.trim()))
            })
        });
    let real = root.join(PROGRAMS).join("python").canonicalize().ok();
    let system = readable_system_directories();
    let mut found: Vec<PathBuf> = Vec::new();
    for programs in [
        written,
        real.and_then(|file| file.parent().map(Path::to_path_buf)),
    ]
    .into_iter()
    .flatten()
    {
        // `.../3.12.1/bin` stands for the installation; on Windows the interpreter is at the top of it.
        let prefix = if programs.file_name().is_some_and(|name| name == "bin") {
            programs.parent().map(Path::to_path_buf)
        } else {
            Some(programs)
        };
        if let Some(prefix) = prefix
            && let Ok(real) = prefix.canonicalize()
            && is_interpreter(&prefix)
            && !system.iter().any(|directory| prefix.starts_with(directory))
            && home.is_none_or(|home| prefix != home.join(".local"))
            && aporia_sandbox::check_exposure(&prefix, home).is_ok()
            && aporia_sandbox::check_exposure(&real, home).is_ok()
            && !found.contains(&prefix)
        {
            found.push(prefix);
        }
    }
    found
}

/// Whether `prefix` is the top of a Python installation: an interpreter, beside its standard library.
fn is_interpreter(prefix: &Path) -> bool {
    if cfg!(windows) {
        return prefix.join("python.exe").is_file() && prefix.join("Lib").join("os.py").is_file();
    }
    ["python3", "python"]
        .iter()
        .any(|name| prefix.join("bin").join(name).is_file())
        && std::fs::read_dir(prefix.join("lib")).is_ok_and(|entries| {
            entries
                .filter_map(Result::ok)
                .any(|entry| entry.path().join("os.py").is_file())
        })
}

/// The directories of the project an editable install put on the import path. An installer writes them
/// either as plain lines of a `.pth` file or, for a package that is not a directory's whole content, as a
/// map in a generated module.
fn editable_directories(root: &Path, source: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut add = |path: &Path| {
        if let Ok(path) = path.canonicalize()
            && let Ok(relative) = path.strip_prefix(source)
            && !path.starts_with(root)
            && !found.iter().any(|known| known == relative)
        {
            found.push(relative.to_path_buf());
        }
    };
    for directory in site_packages(root) {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        let mut files: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
        files.sort();
        for file in files {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            let is_path_file = file.extension().is_some_and(|extension| extension == "pth");
            let is_finder = name.starts_with("__editable__") && name.ends_with(".py");
            if !(is_path_file || is_finder) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            if is_path_file {
                for line in text.lines().map(str::trim) {
                    if Path::new(line).is_absolute() {
                        add(Path::new(line));
                    }
                }
                continue;
            }
            for (package, place) in finder_map(&text) {
                // `{'pkg': '/project/src/pkg'}`: importing `pkg` needs the directory that holds it.
                let mut directory = PathBuf::from(place);
                for _ in package.split('.') {
                    directory.pop();
                }
                add(&directory);
            }
        }
    }
    found
}

/// The pairs of the `MAPPING` a setuptools editable finder starts with.
fn finder_map(text: &str) -> Vec<(String, String)> {
    let Some(line) = text.lines().find(|line| line.starts_with("MAPPING")) else {
        return Vec::new();
    };
    let Some((_, map)) = line.split_once('{') else {
        return Vec::new();
    };
    // Python writes a string with either quote, and doubles the backslashes of a Windows path.
    let mut strings = Vec::new();
    let mut rest = map;
    while let Some(start) = rest.find(['\'', '"']) {
        let quote = rest[start..].chars().next().unwrap_or('\'');
        let body = &rest[start + 1..];
        let Some(end) = body.find(quote) else { break };
        strings.push(body[..end].replace("\\\\", "\\"));
        rest = &body[end + 1..];
    }
    strings
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[package, place]| (package.clone(), place.clone()))
        .collect()
}

fn site_packages(root: &Path) -> Vec<PathBuf> {
    if cfg!(windows) {
        return vec![root.join("Lib").join("site-packages")];
    }
    let Ok(versions) = std::fs::read_dir(root.join("lib")) else {
        return Vec::new();
    };
    versions
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("site-packages"))
        .filter(|path| path.is_dir())
        .collect()
}

/// The packages the project's own `package.json` asks for, the ones its code needs before its tools.
fn node_packages(source: &Path) -> Vec<String> {
    let manifest = std::fs::read_to_string(source.join("package.json"))
        .ok()
        .and_then(|text| Json::parse(&text).ok());
    ["dependencies", "devDependencies"]
        .iter()
        .filter_map(|key| manifest.as_ref()?.get(key).and_then(crate::json::fields))
        .flatten()
        .map(|(name, _)| name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Project(PathBuf);

    impl Project {
        fn new(files: &[(&str, &str)]) -> Self {
            let root = std::env::temp_dir().join(format!(
                "aporia-dependencies-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&root).expect("root");
            let project = Self(root.canonicalize().expect("canonical"));
            for (path, text) in files {
                project.write(path, text);
            }
            project
        }

        fn write(&self, path: &str, text: &str) {
            let file = self.0.join(path);
            std::fs::create_dir_all(file.parent().expect("parent")).expect("directory");
            std::fs::write(file, text).expect("file");
        }

        /// What the copy would report about these paths.
        fn copy(files: &[&str], ignored: &[&str]) -> CopyReport {
            CopyReport {
                files: files
                    .iter()
                    .map(|path| aporia_sandbox::FileRecord {
                        path: (*path).to_string(),
                        bytes: 0,
                        sha256: String::new(),
                    })
                    .collect(),
                ignored: ignored.iter().map(ToString::to_string).collect(),
                left_out: Vec::new(),
                total_bytes: 0,
            }
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const PACKAGES: &str = if cfg!(windows) {
        "Lib/site-packages"
    } else {
        "lib/python3.12/site-packages"
    };

    fn value<'a>(environment: &'a [(String, String)], name: &str) -> Option<&'a str> {
        environment
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn an_editable_install_is_imported_from_the_workspace() {
        let project = Project::new(&[
            (".venv/pyvenv.cfg", "home = /usr/bin\n"),
            ("src/pkg/__init__.py", ""),
            ("lib/other/__init__.py", ""),
        ]);
        let (plain, mapped) = (project.0.join("src"), project.0.join("lib/other"));
        project.write(
            &format!(".venv/{PACKAGES}/_pkg.pth"),
            &format!("import x\n/nowhere\n{}\n", plain.display()),
        );
        project.write(
            &format!(".venv/{PACKAGES}/__editable___other_finder.py"),
            &format!(
                "import os\nMAPPING: dict[str, str] = {{'other': '{}'}}\n",
                mapped.display().to_string().replace('\\', "\\\\")
            ),
        );
        let found = Dependencies::find(&project.0, &Project::copy(&[], &[".venv"]), |_| None);

        let workspace = Path::new("workspace");
        let environment = found.environment(workspace, Some("rest".as_ref()), true);
        let paths: Vec<PathBuf> =
            std::env::split_paths(value(&environment, "PYTHONPATH").expect("a path")).collect();
        assert_eq!(paths, [workspace.join("lib"), workspace.join("src")]);
        let programs: Vec<PathBuf> =
            std::env::split_paths(value(&environment, "PATH").expect("a path")).collect();
        assert_eq!(
            programs,
            [
                project.0.join(".venv").join(PROGRAMS),
                PathBuf::from("rest")
            ]
        );
        assert!(found.read_only().contains(&project.0.join(".venv")));
    }

    #[test]
    fn the_activated_environment_wins_and_of_several_none_is_guessed() {
        let project = Project::new(&[
            ("a/one/pyvenv.cfg", ""),
            ("b/two/pyvenv.cfg", ""),
            ("active/pyvenv.cfg", ""),
        ]);
        let root = |ignored: &[&str], activated: Option<&str>| {
            environment_root(&project.0, &Project::copy(&[], ignored), activated)
        };
        assert_eq!(root(&["a/one", "b/two"], None), None);
        assert_eq!(root(&["a/one"], None), Some(project.0.join("a/one")));
        let active = project.0.join("active");
        assert_eq!(
            root(&["a/one"], Some(&active.to_string_lossy())),
            Some(active)
        );
        assert_eq!(
            root(&["a/one"], Some("/nowhere")),
            Some(project.0.join("a/one")),
            "a variable left over from a deleted environment is no answer"
        );
    }

    // The layout of an installation is another one on Windows, where nothing is confined by a view yet.
    #[cfg(unix)]
    #[test]
    fn a_projects_environment_cannot_name_a_directory_that_is_no_interpreter() {
        let project = Project::new(&[
            ("home/documents/letter.txt", "private"),
            ("home/tools/3.12/bin/python3", ""),
            ("home/tools/3.12/lib/python3.12/os.py", ""),
        ]);
        let home = project.0.join("home");
        let named = |place: &str| {
            let programs = home.join(place).join("bin");
            project.write(
                ".venv/pyvenv.cfg",
                &format!("home = {}\n", programs.display()),
            );
            base_interpreter(&project.0.join(".venv"), Some(&home))
        };
        assert_eq!(named("tools/3.12"), [home.join("tools/3.12")]);
        assert!(named("documents").is_empty());
        assert!(named(".").is_empty());
        project.write(
            ".venv/pyvenv.cfg",
            &format!("home = {}\n", home.join("documents").display()),
        );
        assert!(base_interpreter(&project.0.join(".venv"), Some(&home)).is_empty());
    }

    #[test]
    fn only_the_registry_of_the_cargo_home_is_read() {
        let project = Project::new(&[
            ("home/.cargo/registry/cache/x", ""),
            ("home/.cargo/registry/index/x", ""),
            ("home/.cargo/credentials.toml", "token"),
        ]);
        let home = project.0.join("home").to_string_lossy().into_owned();
        let look = |files: &[&str]| {
            Dependencies::find(&project.0, &Project::copy(files, &[]), |name| {
                (name == "HOME").then(|| home.clone())
            })
        };
        assert_eq!(look(&["README.md"]), Dependencies::default());
        let found = look(&["crates/a/Cargo.toml"]);
        let registry = project.0.join("home/.cargo/registry");
        assert_eq!(
            found.read_only(),
            [registry.join("cache"), registry.join("index")]
        );
        assert_eq!(
            value(
                &found.environment(Path::new("w"), None, true),
                "CARGO_NET_OFFLINE"
            ),
            Some("true")
        );
        assert!(found.environment(Path::new("w"), None, false).is_empty());

        #[cfg(unix)]
        {
            let (own, outside) = (project.0.join("private"), project.0.join("outside"));
            std::fs::create_dir_all(&own).expect("private home");
            std::fs::create_dir_all(&outside).expect("outside");
            found.furnish(&own).expect("furnished");
            found.furnish(&own).expect("and again");
            assert!(own.join(".cargo/registry/cache/x").is_file());
            // A program that ran put a link in the place of the directory.
            std::fs::remove_dir_all(own.join(".cargo")).expect("remove");
            std::os::unix::fs::symlink(&outside, own.join(".cargo")).expect("link");
            found.furnish(&own).expect("nothing to do");
            assert_eq!(std::fs::read_dir(&outside).expect("outside").count(), 0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn modules_that_are_a_link_out_of_the_project_are_not_brought_in() {
        let project = Project::new(&[
            ("private/letter.txt", ""),
            ("project/packages/a/index.js", ""),
        ]);
        let source = project.0.join("project");
        let find = |target: &str| {
            let link = source.join("node_modules");
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(target, link).expect("link");
            Dependencies::find(&source, &Project::copy(&[], &["node_modules"]), |_| None)
        };
        let outside = find("../private");
        assert!(outside.to_copy().is_empty());
        assert!(outside.sentences()[0].contains("a link out of the project"));
        assert_eq!(find("packages").to_copy(), ["node_modules"]);
    }

    #[test]
    fn what_was_never_installed_is_said() {
        let project = Project::new(&[("package.json", r#"{"devDependencies":{"vitest":"^3"}}"#)]);
        let found = Dependencies::find(
            &project.0,
            &Project::copy(&["package.json", "requirements.txt"], &[]),
            |_| None,
        );
        let said = found.sentences().join("\n");
        assert!(said.contains("no virtual environment was found"), "{said}");
        assert!(said.contains("not installed: `vitest`."), "{said}");
    }
}
