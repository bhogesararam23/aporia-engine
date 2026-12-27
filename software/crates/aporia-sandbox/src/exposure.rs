//! What a toolchain needs to be visible, worked out from the machine rather than listed by hand.
//!
//! An isolated command sees a view that holds only what its policy exposed, so `python`, `node` and
//! `cargo` are only usable if the directories they live in are on the list. This module derives that
//! list from `PATH` and the two variables a Rust toolchain keeps its home in, and nothing else:
//!
//! * the system directories (`/usr`, `/bin`, `/sbin`, `/lib*`), read-only;
//! * each `PATH` entry outside them, read-only; for a conventional prefix (`/opt/node22/bin`) the
//!   prefix itself, because the interpreter's libraries live beside its `bin`. Under the home directory,
//!   where version managers install, the prefix is exposed only when it holds an installation (a `lib`
//!   beside the `bin`), and never the home itself or `~/.local`, which hold other things;
//! * the whole directory of a version manager whose shims are on `PATH`, and the variable that names it,
//!   because a shim reads the manager's files to find the real program;
//! * `RUSTUP_HOME`, read-only, and the variable that tells `rustup` where it is. `CARGO_HOME` is
//!   **not** exposed: it holds registry credentials, and an empty one in the private home is what a
//!   command gets.
//!
//! The result is a starting point the person can see (it is recorded) and extend with an explicit
//! exposure; it is never widened silently. Nothing under the user's home other than a `PATH` entry
//! and the Rust toolchain is added.

use crate::isolation::check_exposure;
use std::path::{Path, PathBuf};

/// The directories every dynamically linked program needs. Whichever of them exist are exposed.
#[must_use]
pub fn system_directories() -> Vec<PathBuf> {
    [
        "/usr", "/bin", "/sbin", "/lib", "/lib32", "/lib64", "/libx32",
    ]
    .iter()
    .map(PathBuf::from)
    .filter(|path| std::fs::symlink_metadata(path).is_ok())
    .collect()
}

/// Directories every unprivileged process can already read on this platform, which a view must not
/// touch. On Unix they are the exposed system directories. On Windows they are the system root and
/// the Program Files directories, whose ACLs already allow `ALL APPLICATION PACKAGES` to read and
/// execute, and which are owned by `TrustedInstaller`: granting anything there would rewrite the ACL
/// of the whole operating system, and is not needed.
#[must_use]
pub fn readable_system_directories() -> Vec<PathBuf> {
    if cfg!(windows) {
        let mut found: Vec<PathBuf> = [
            "SystemRoot",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramW6432",
        ]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .collect();
        found.sort();
        found.dedup();
        found
    } else {
        system_directories()
    }
}

/// A derived set of read-only exposures, the environment that goes with them, and what was left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Toolchain {
    pub read_only: Vec<PathBuf>,
    pub env: Vec<(String, String)>,
    /// Entries that were considered and not exposed, with the reason.
    pub skipped: Vec<String>,
}

/// Work out the toolchain exposure from `path_var` (the value of `PATH`), the user's `home`, and the
/// Rust variables. Pure: nothing is read except to check that a directory exists.
#[must_use]
pub fn toolchain(
    path_var: &str,
    home: Option<&Path>,
    cargo_home: Option<&Path>,
    rustup_home: Option<&Path>,
) -> Toolchain {
    let mut out = Toolchain::default();
    let system = readable_system_directories();
    let add = |out: &mut Toolchain, path: PathBuf| {
        if out.read_only.contains(&path) {
            return;
        }
        match check_exposure(&path, home) {
            Ok(()) => out.read_only.push(path),
            Err(reason) => out.skipped.push(reason),
        }
    };
    let default_cargo = home.map(|home| home.join(".cargo"));
    let cargo_bin = cargo_home
        .map(Path::to_path_buf)
        .or(default_cargo)
        .map(|dir| dir.join("bin"));
    let mut rustup_proxy_dirs: Vec<PathBuf> = Vec::new();
    for entry in std::env::split_paths(path_var).filter(|entry| !entry.as_os_str().is_empty()) {
        let entry_dir = entry.clone();
        if !entry.is_absolute() || !entry.is_dir() {
            continue;
        }
        if system.iter().any(|dir| entry.starts_with(dir)) {
            continue;
        }
        let under_home = home.is_some_and(|home| entry.starts_with(home));
        if let Some((manager, variable)) = version_manager(&entry) {
            out.env
                .push((variable.to_string(), manager.to_string_lossy().to_string()));
            add(&mut out, manager);
            continue;
        }
        let exposed = if let Some(prefix) = home.and_then(|home| installation(&entry, home)) {
            prefix
        } else if !under_home
            && entry.file_name().is_some_and(|name| name == "bin")
            && entry
                .parent()
                .is_some_and(|prefix| prefix.components().count() >= 3)
        {
            // `/opt/node22/bin` -> `/opt/node22`: the libraries sit next to the executables. At least
            // three components, so `/opt/bin` does not expose `/opt`.
            entry.parent().map(Path::to_path_buf).unwrap_or(entry)
        } else {
            entry
        };
        // Remembered for the rustup check below: where the proxy sits is where it was found on `PATH`,
        // not where its prefix was exposed (`/opt/homebrew/bin` is exposed as `/opt/homebrew`).
        if ["rustup", "cargo", "rustup.exe", "cargo.exe"]
            .iter()
            .any(|name| entry_dir.join(name).is_file())
        {
            rustup_proxy_dirs.push(entry_dir);
        }
        add(&mut out, exposed);
    }
    // A rustup-managed toolchain: `cargo` on `PATH` is a proxy that reads the toolchain from here.
    let rustup = rustup_home
        .map(Path::to_path_buf)
        .or_else(|| home.map(|home| home.join(".rustup")));
    // `cargo` is found either in the cargo home's own `bin`, or wherever else a package manager put the
    // proxies (Homebrew's `rustup` on a macOS runner); in both cases the toolchains are in the rustup
    // home, and the proxy cannot find them without it.
    let proxy_exposed = cargo_bin
        .as_ref()
        .is_some_and(|bin| out.read_only.contains(bin))
        || rustup_proxy_dirs
            .iter()
            .any(|dir| out.read_only.iter().any(|exposed| dir.starts_with(exposed)));
    if let Some(rustup) = rustup
        && proxy_exposed
        && rustup.is_dir()
    {
        add(&mut out, rustup.clone());
        out.env.push((
            "RUSTUP_HOME".to_string(),
            rustup.to_string_lossy().to_string(),
        ));
    }
    out
}

/// The installation under `home` that `programs` (a `bin` directory) belongs to.
fn installation(programs: &Path, home: &Path) -> Option<PathBuf> {
    let prefix = programs.parent()?;
    let own = programs.starts_with(home)
        && programs.file_name().is_some_and(|name| name == "bin")
        && prefix != home
        && ![".local", ".cargo"]
            .iter()
            .any(|shared| prefix == home.join(shared));
    (own && prefix.join("lib").is_dir()).then(|| prefix.to_path_buf())
}

/// The version manager whose shims or programs `entry` holds, and the variable it finds itself by.
fn version_manager(entry: &Path) -> Option<(PathBuf, &'static str)> {
    let manager = entry.parent()?;
    let last = entry.file_name()?;
    if last != "shims" && last != "bin" {
        return None;
    }
    let variable = match manager.file_name()?.to_str()? {
        ".pyenv" => "PYENV_ROOT",
        ".rbenv" => "RBENV_ROOT",
        ".nodenv" => "NODENV_ROOT",
        ".volta" => "VOLTA_HOME",
        ".asdf" => "ASDF_DATA_DIR",
        // Lean's: `lake` and `lean` on `PATH` start the version a project names.
        ".elan" => "ELAN_HOME",
        _ => return None,
    };
    Some((manager.to_path_buf(), variable))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unix paths: the view they describe exists only where such paths do.
    #[cfg(unix)]
    #[test]
    fn a_version_managers_installation_is_exposed_whole_and_the_home_never_is() {
        let temp = std::env::temp_dir().join(format!("aporia-exposure-vm-{}", std::process::id()));
        let home = temp.join("home");
        let entries = [
            ".nvm/versions/node/v22/bin",
            ".nvm/versions/node/v22/lib",
            ".pyenv/shims",
            ".pyenv/bin",
            ".local/bin",
            ".local/lib",
            "bin",
            "lib",
            "go/bin",
        ];
        for entry in entries {
            std::fs::create_dir_all(home.join(entry)).expect("directory");
        }
        let path = std::env::join_paths(
            entries
                .iter()
                .filter(|entry| !entry.ends_with("lib"))
                .map(|entry| home.join(entry)),
        )
        .expect("path");
        let found = toolchain(&path.to_string_lossy(), Some(&home), None, None);
        let expected: Vec<PathBuf> = [
            ".nvm/versions/node/v22",
            ".pyenv",
            ".local/bin",
            "bin",
            "go/bin",
        ]
        .iter()
        .map(|entry| home.join(entry))
        .collect();
        assert_eq!(found.read_only, expected);
        assert!(found.env.contains(&(
            "PYENV_ROOT".to_string(),
            home.join(".pyenv").to_string_lossy().to_string()
        )));
        std::fs::remove_dir_all(&temp).ok();
    }

    // Unix paths: the view they describe exists only where such paths do.
    #[cfg(unix)]
    #[test]
    fn a_path_entry_under_a_conventional_prefix_exposes_the_prefix_not_its_parent() {
        let temp = std::env::temp_dir().join(format!("aporia-exposure-{}", std::process::id()));
        let bin = temp.join("opt").join("node22").join("bin");
        std::fs::create_dir_all(&bin).expect("dirs");
        let found = toolchain(
            &bin.to_string_lossy(),
            Some(Path::new("/home/ada")),
            None,
            None,
        );
        assert_eq!(found.read_only, vec![temp.join("opt").join("node22")]);
        std::fs::remove_dir_all(&temp).ok();
    }

    // Unix paths: the view they describe exists only where such paths do.
    #[cfg(unix)]
    #[test]
    fn the_cargo_home_is_never_exposed_and_the_rustup_home_is_when_cargo_is_on_the_path() {
        let temp = std::env::temp_dir().join(format!("aporia-exposure-rs-{}", std::process::id()));
        let home = temp.join("home");
        let cargo_bin = home.join(".cargo").join("bin");
        let rustup = home.join(".rustup");
        std::fs::create_dir_all(&cargo_bin).expect("cargo bin");
        std::fs::create_dir_all(&rustup).expect("rustup");
        std::fs::write(
            home.join(".cargo").join("credentials.toml"),
            "token = \"x\"",
        )
        .expect("c");
        let found = toolchain(&cargo_bin.to_string_lossy(), Some(&home), None, None);
        assert!(found.read_only.contains(&cargo_bin), "{found:?}");
        assert!(found.read_only.contains(&rustup), "{found:?}");
        assert!(
            !found.read_only.contains(&home.join(".cargo")),
            "the cargo home holds credentials and must stay out: {found:?}"
        );
        assert_eq!(
            found.env,
            vec![(
                "RUSTUP_HOME".to_string(),
                rustup.to_string_lossy().to_string()
            )]
        );
        std::fs::remove_dir_all(&temp).ok();
    }

    // Unix paths: the view they describe exists only where such paths do.
    #[cfg(unix)]
    #[test]
    fn a_rustup_proxy_in_a_package_managers_prefix_still_gets_the_rustup_home() {
        let temp =
            std::env::temp_dir().join(format!("aporia-exposure-brew-{}", std::process::id()));
        let home = temp.join("home");
        let prefix_bin = temp.join("opt").join("homebrew").join("bin");
        let rustup = home.join(".rustup");
        std::fs::create_dir_all(&prefix_bin).expect("prefix bin");
        std::fs::create_dir_all(&rustup).expect("rustup");
        std::fs::write(prefix_bin.join("cargo"), b"#!/bin/sh\n").expect("proxy");
        let found = toolchain(&prefix_bin.to_string_lossy(), Some(&home), None, None);
        assert!(
            found.read_only.contains(&temp.join("opt").join("homebrew")),
            "{found:?}"
        );
        assert!(found.read_only.contains(&rustup), "{found:?}");
        assert_eq!(found.env.len(), 1, "{found:?}");
        // The same layout with no proxy on the path exposes nothing of the rustup home.
        std::fs::remove_file(prefix_bin.join("cargo")).expect("remove");
        let without = toolchain(&prefix_bin.to_string_lossy(), Some(&home), None, None);
        assert!(!without.read_only.contains(&rustup), "{without:?}");
        std::fs::remove_dir_all(&temp).ok();
    }

    #[test]
    fn system_directories_and_missing_entries_add_nothing() {
        let found = toolchain("/usr/bin:/nonexistent/bin:relative", None, None, None);
        assert!(found.read_only.is_empty(), "{found:?}");
    }
}
