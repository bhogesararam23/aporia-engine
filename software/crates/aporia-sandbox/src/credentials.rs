//! Files that hold credentials, told by their name.
//!
//! A project's `.env` or private key is of no use to a model, and with a hosted model everything that is
//! read leaves the machine. So such a file stays out of the copy unless the person asks for it by name. A name
//! that is as often harmless (`server.pem`, `.npmrc`) is judged by what is inside.
//!
//! This is not a search for secrets. A password in `config.py` is not found, and the documentation says so.

use std::fs::File;
use std::io::Read;
use std::path::Path;

/// How much of a file with an ambiguous name is looked at.
const LOOKED_AT: u64 = 64 * 1024;

const NAMES: &[(&str, &str)] = &[
    (".netrc", "logins for hosts"),
    ("_netrc", "logins for hosts"),
    (".pgpass", "database passwords"),
    (".git-credentials", "logins for Git hosts"),
    (".pypirc", "logins for package indexes"),
    (".dockercfg", "logins for container registries"),
    ("id_rsa", "a private key"),
    ("id_dsa", "a private key"),
    ("id_ecdsa", "a private key"),
    ("id_ed25519", "a private key"),
];

/// A name that means credentials only in its own directory.
const IN_DIRECTORY: &[(&str, &str, &str)] = &[
    (".aws", "credentials", "keys of a cloud account"),
    (".docker", "config.json", "logins for container registries"),
    (".kube", "config", "logins for clusters"),
    (".streamlit", "secrets.toml", "secrets of an application"),
    (".cargo", "credentials.toml", "a registry token"),
];

/// Endings of files that are nothing but keys.
const KEY_STORES: &[&str] = &["p12", "pfx", "jks", "keystore", "ppk"];

/// What a file with this ending has to contain.
const JUDGED_BY_CONTENT: &[(&str, &[&str], &str)] = &[
    ("pem", &["PRIVATE KEY-----"], "a private key"),
    ("key", &["PRIVATE KEY-----"], "a private key"),
    (
        "json",
        &["\"private_key\"", "\"client_secret\""],
        "keys of a service account",
    ),
    ("npmrc", &["_auth", "_password"], "a registry token"),
];

/// Files that show what a `.env` looks like, for people to copy.
const PATTERNS: &[&str] = &["example", "sample", "template", "dist", "defaults"];

/// What the file at `path` holds if it holds credentials, in words for a person.
#[must_use]
pub fn holds_credentials(path: &Path) -> Option<&'static str> {
    // The same file on a system that does not tell capitals from small letters.
    let name = path.file_name()?.to_string_lossy().to_lowercase();
    let directory = path
        .parent()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if is_environment_file(&name) {
        return Some("settings that often hold passwords and keys");
    }
    if let Some((_, what)) = NAMES.iter().find(|(known, _)| *known == name) {
        return Some(what);
    }
    if let Some((_, _, what)) = IN_DIRECTORY
        .iter()
        .find(|(place, known, _)| *place == directory && *known == name)
    {
        return Some(what);
    }
    let ending = name.rsplit_once('.').map(|(_, ending)| ending)?;
    if KEY_STORES.contains(&ending) {
        return Some("a key store");
    }
    let (_, marks, what) = JUDGED_BY_CONTENT
        .iter()
        .find(|(known, _, _)| *known == ending)?;
    let start = beginning(path)?;
    marks
        .iter()
        .any(|mark| start.contains(mark))
        .then_some(*what)
}

/// `.env`, `.env.local`, `production.env`, and not `.env.example`.
fn is_environment_file(name: &str) -> bool {
    let parts: Vec<&str> = name.split('.').collect();
    let is_one = name.starts_with(".env.") || (parts.len() > 1 && parts.last() == Some(&"env"));
    is_one && !parts.iter().any(|part| PATTERNS.contains(part))
}

fn beginning(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(LOOKED_AT)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_that_mean_credentials_are_told_from_their_neighbours() {
        for name in [
            ".env",
            ".ENV",
            "app/.env.local",
            ".env.production",
            "deploy/prod.env",
            ".netrc",
            "keys/id_ed25519",
            ".aws/credentials",
            "certs/client.p12",
        ] {
            assert!(holds_credentials(Path::new(name)).is_some(), "{name}");
        }
        for name in [
            ".env.example",
            ".env.sample",
            "example.env",
            ".envrc.md",
            "environment.yml",
            "id_ed25519.pub",
            "credentials",
            "src/credentials.rs",
            "env",
            "config.json",
        ] {
            assert_eq!(holds_credentials(Path::new(name)), None, "{name}");
        }
    }

    #[test]
    fn an_ambiguous_name_is_judged_by_what_is_inside() {
        let place = std::env::temp_dir().join(format!("aporia-credentials-{}", std::process::id()));
        std::fs::create_dir_all(&place).expect("directory");
        let judged = |name: &str, text: &str| {
            std::fs::write(place.join(name), text).expect("file");
            holds_credentials(&place.join(name)).is_some()
        };
        // Put together here, so that no scanner takes this file for one that holds a key.
        let key = format!("-----BEGIN {} KEY-----\nabc\n", "PRIVATE");
        assert!(judged("server.pem", &key));
        assert!(judged("server.key", &key));
        assert!(!judged("ca.pem", "-----BEGIN CERTIFICATE-----\nabc\n"));
        assert!(judged("account.json", r#"{"private_key": "x"}"#));
        assert!(!judged("package.json", r#"{"name": "x"}"#));
        assert!(judged(".npmrc", "//registry.npmjs.org/:_authToken=x\n"));
        assert!(!judged(".npmrc", "save-exact=true\n"));
        std::fs::remove_dir_all(&place).expect("removed");
    }
}
