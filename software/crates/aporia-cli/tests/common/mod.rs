//! Helpers the integration tests of this crate share.
//!
//! Each test file is its own crate and includes this module with `mod common;`, so a helper one file
//! does not use would otherwise be reported as dead code there.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

/// A fresh directory under the system temporary directory, removed when it goes out of scope.
/// The name carries the process id and a counter, so tests running in parallel never share one.
pub struct Temp(pub PathBuf);

impl Temp {
    /// Create the directory. `tag` only makes a leftover directory recognisable.
    pub fn new(tag: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "aporia-test-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("temp");
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
