//! `aporia prove --lean`: the laws of the catalogue in Lean, as they are in `software/lean/Laws`.
//!
//! That they build is for Lean to say, in CI (`.github/workflows/lean.yml`). Here they are compared with
//! what the program writes today. `APORIA_WRITE_TABLES=1` writes them.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

fn software() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A folder that is gone when the test is over.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("aporia-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn models() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for field in std::fs::read_dir(software().join("domains")).unwrap() {
        let field = field.unwrap().path();
        if field.is_dir() {
            let files = std::fs::read_dir(field).unwrap();
            out.extend(files.map(|f| f.unwrap().path()));
        }
    }
    out.retain(|p| p.extension().is_some_and(|e| e == "ap"));
    out.sort();
    out
}

/// `bernoulli-inequality.ap` as `BernoulliInequality`.
fn title(path: &Path) -> String {
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    stem.split('-')
        .map(|p| p[..1].to_uppercase() + &p[1..])
        .collect()
}

fn lean(model: &Path, to: &Path) -> (Option<i32>, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_aporia"))
        .arg("prove")
        .arg(model)
        .args(["--reading", "real", "--boxes", "2000", "--lean"])
        .arg(to)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn ranges(n: usize) -> String {
    format!("{n} range{}", if n == 1 { "" } else { "s" })
}

/// Which laws are proven in Lean, and by what.
fn overview(laws: &BTreeMap<String, String>) -> String {
    let proofs = software().join("lean/Proofs");
    let by_hand: String = std::fs::read_dir(proofs)
        .unwrap()
        .map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap())
        .collect();
    let mut rows = String::new();
    let mut counts = [0, 0, 0];
    for (name, text) in laws {
        // The theorems about ranges, without the pieces of a long calculation.
        let shown: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("theorem "))
            .filter(|l| {
                ["claim", "holds", "broken"]
                    .iter()
                    .any(|w| l.starts_with(w))
            })
            .filter(|l| !l.split(' ').next().unwrap().contains("_part"))
            .map(|l| l.split(" := by").next().unwrap())
            .collect();
        let (kind, what) = if by_hand.contains(&format!("theorem {name}.claim1 ")) {
            (1, "for every input, by hand".to_string())
        } else if shown.is_empty() {
            (2, "stated and not proven".to_string())
        } else if shown.iter().all(|l| l.starts_with("claim")) {
            (0, "for every input, by the checker".to_string())
        } else {
            let holds = shown.iter().filter(|l| l.starts_with("holds")).count();
            let broken = shown.iter().filter(|l| l.starts_with("broken")).count();
            let box_ = if shown.iter().any(|l| l.contains("_box")) {
                ", each a box"
            } else {
                ""
            };
            (
                0,
                format!(
                    "holds on {} and is broken on {}{box_}, by the checker",
                    ranges(holds),
                    ranges(broken)
                ),
            )
        };
        counts[kind] += 1;
        let says = text.lines().nth(1).unwrap_or_default().replace('|', "\\|");
        let _ = writeln!(rows, "| [`{name}`](Laws/{name}.lean) | {says} | {what} |");
    }
    format!(
        "# The laws in Lean\n\nAll {} laws of the [catalogue](../../documentation/domains.md) are stated in Lean. {} are proven by the checker of this\nproject, {} by hand, and {} are stated and not proven. A law with a border is proven on both sides of it, up to a small\ndistance; with several inputs, on the largest box of each kind. Written by a test (`crates/aporia-cli/tests/lean.rs`).\n\n| law | what it says | what Lean has |\n|---|---|---|\n{rows}",
        laws.len(),
        counts[0],
        counts[1],
        counts[2]
    )
}

#[test]
fn every_law_is_in_lean_as_the_program_writes_it() {
    let folder = Folder::new("laws");
    let waiting = Mutex::new(models());
    let made: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let Some(model) = waiting.lock().unwrap().pop() else {
                        return;
                    };
                    let name = title(&model);
                    let file = folder.0.join(format!("{name}.lean"));
                    let (_, said) = lean(&model, &file);
                    let text =
                        std::fs::read_to_string(&file).unwrap_or_else(|_| panic!("{name}: {said}"));
                    made.lock().unwrap().insert(name, text);
                }
            });
        }
    });
    let mut made = made.into_inner().unwrap();
    assert!(made.len() > 100);
    let overview = overview(&made);
    let imports: Vec<String> = made.keys().map(|n| format!("import Laws.{n}")).collect();
    let all = imports.join("\n") + "\n";
    let to = software().join("lean");
    let write = std::env::var_os("APORIA_WRITE_TABLES").is_some();
    let files = std::mem::take(&mut made)
        .into_iter()
        .map(|(name, text)| (to.join("Laws").join(format!("{name}.lean")), text));
    for (path, text) in files.chain([(to.join("Laws.lean"), all), (to.join("LAWS.md"), overview)]) {
        if write {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, text).unwrap();
        } else {
            let there = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                there.replace("\r\n", "\n") == text,
                "{} is not what the program writes: run this test with APORIA_WRITE_TABLES=1",
                path.display()
            );
        }
    }
}
