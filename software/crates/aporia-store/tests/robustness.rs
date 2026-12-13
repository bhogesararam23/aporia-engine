//! Robustness: an archive directory that was damaged, truncated or hand-edited is refused with an
//! error, and never panics a reader.
//!
//! A committed archive is copied, one of its files is mutated (bytes flipped, a range removed or
//! repeated, the file truncated) from a fixed seed, and the readers are run over the result:
//! verification, opening and replay. A directory whose files no longer match is expected to be
//! refused; the only failure here is a panic.

use aporia_store::{Loaded, replay_dir, store::verify_directory};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn mutate(rng: &mut Rng, bytes: &mut Vec<u8>) {
    for _ in 0..1 + rng.below(4) {
        if bytes.is_empty() {
            bytes.push(0);
        }
        let at = rng.below(bytes.len());
        match rng.below(5) {
            0 => bytes.truncate(at),
            1 => {
                let end = (at + 1 + rng.below(40)).min(bytes.len());
                bytes.drain(at..end);
            }
            2 => {
                let end = (at + 1 + rng.below(40)).min(bytes.len());
                let dup: Vec<u8> = bytes[at..end].to_vec();
                for (i, b) in dup.iter().enumerate() {
                    bytes.insert(at + i, *b);
                }
            }
            3 => bytes[at] ^= 1 << rng.below(8),
            _ => {
                bytes[at] =
                    [b'{', b'}', b'"', b'\\', b'0', b'9', b'-', b'e', 0xff, 0x00][rng.below(10)]
            }
        }
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create");
    for entry in std::fs::read_dir(from).expect("read").flatten() {
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy");
        }
    }
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read").flatten() {
        if entry.path().is_dir() {
            files(&entry.path(), out);
        } else {
            out.push(entry.path());
        }
    }
}

#[test]
fn a_damaged_archive_is_refused_and_never_panics_a_reader() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../aporia-cli/tests/fixtures/archive-sqrt_domain");
    assert!(
        source.join("manifest.json").is_file(),
        "the fixture archive is missing"
    );
    let work = std::env::temp_dir().join(format!("aporia-store-robust-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    let mut originals = Vec::new();
    files(&source, &mut originals);
    originals.sort();
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let mut bad = Vec::new();
    for round in 0..400 {
        let dir = work.join(format!("r{}", round % 8));
        let _ = std::fs::remove_dir_all(&dir);
        copy_dir(&source, &dir);
        let relative = originals[rng.below(originals.len())]
            .strip_prefix(&source)
            .expect("relative")
            .to_path_buf();
        let target = dir.join(&relative);
        let mut bytes = std::fs::read(&target).expect("read");
        mutate(&mut rng, &mut bytes);
        std::fs::write(&target, &bytes).expect("write");
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let _ = verify_directory(&dir);
            let _ = Loaded::open(&dir);
            let _ = replay_dir(&dir);
        }));
        if outcome.is_err() {
            bad.push(relative);
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(bad.is_empty(), "a reader panicked on a damaged {bad:?}");
}
