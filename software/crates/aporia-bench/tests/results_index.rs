//! The results directory and its README describe each other.
//!
//! `benchmarks/results/` holds one `results-*.json` per measurement, and the README's table is how a
//! reader finds out what each one is. Eight documents once sat in the directory cited only by their
//! identity in prose, so a file could be there with no row naming it, and a row could outlive a file.
//! This test keeps the two in step, so an unexplained 300 KB document cannot be added quietly.

use std::collections::BTreeSet;
use std::path::PathBuf;

fn results() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/results")
}

fn names_in(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find("results-") {
        let tail = &rest[start..];
        let end = tail.find(".json").map_or(tail.len(), |i| i + ".json".len());
        let name = &tail[..end];
        if name.ends_with(".json")
            && name[..name.len() - ".json".len()]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            found.insert(name.to_string());
        }
        rest = &tail["results-".len()..];
    }
    found
}

#[test]
fn every_results_file_has_a_row_and_every_row_has_a_file() {
    let dir = results();
    let on_disk: BTreeSet<String> = std::fs::read_dir(&dir)
        .expect("the results directory exists")
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("results-") && n.ends_with(".json"))
        .collect();
    assert!(!on_disk.is_empty(), "no results found in {dir:?}");

    let readme = std::fs::read_to_string(dir.join("README.md")).expect("results/README.md");
    // The table rows only: a filename quoted in prose is a mention, not an index entry.
    let table: String = readme
        .lines()
        .filter(|l| l.starts_with("| `results-"))
        .collect::<Vec<_>>()
        .join("\n");
    let listed = names_in(&table);

    let unlisted: Vec<&String> = on_disk.difference(&listed).collect();
    let missing: Vec<&String> = listed.difference(&on_disk).collect();
    assert!(
        unlisted.is_empty(),
        "results documents with no row in results/README.md: {unlisted:?}"
    );
    assert!(
        missing.is_empty(),
        "rows in results/README.md that name no file: {missing:?}"
    );
}
