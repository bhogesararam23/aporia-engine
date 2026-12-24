//! What the copy promises: complete regular content, a digest for every file, named refusals, and
//! no half-written workspace left behind.

use aporia_sandbox::{CopyLimits, Sandbox, SandboxError};
use std::path::Path;

mod common;
use common::Temp;

fn write(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent");
    }
    std::fs::write(path, bytes).expect("write");
}

fn project() -> Temp {
    let temp = Temp::new("project");
    let root = temp.path().join("project");
    write(&root.join("README.md"), b"# a project\n");
    write(&root.join("src/lib.rs"), b"pub fn answer() -> u32 { 42 }\n");
    write(&root.join("tests/test_answer.py"), b"def test_it(): pass\n");
    // Directories that are never project content, at any depth.
    write(&root.join(".git/HEAD"), b"ref: refs/heads/main\n");
    write(&root.join("target/junk.bin"), b"junk");
    write(&root.join("target/CACHEDIR.TAG"), b"Signature: x");
    write(&root.join("node_modules/pkg/index.js"), b"module");
    write(&root.join("__pycache__/x.pyc"), b"bytecode");
    write(&root.join(".venv/pyvenv.cfg"), b"home");
    write(&root.join(".scratch/note.txt"), b"scratch");
    temp
}

#[test]
fn copies_regular_files_and_records_a_digest_for_each() {
    let temp = project();
    let source = temp.path().join("project");
    let workspace = temp.path().join("work");

    let (sandbox, report) = Sandbox::create(&source, &workspace).expect("copy");

    assert_eq!(
        sandbox.root(),
        workspace.canonicalize().expect("canonical workspace")
    );
    let paths: Vec<&str> = report.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        vec!["README.md", "src/lib.rs", "tests/test_answer.py"],
        "the report must name exactly the copied project content"
    );
    for file in &report.files {
        let bytes = std::fs::read(workspace.join(&file.path)).expect("copied file");
        assert_eq!(file.bytes, bytes.len() as u64, "{}", file.path);
        assert_eq!(
            file.sha256,
            aporia_store::digest::sha256_hex(&bytes),
            "{} has the wrong digest",
            file.path
        );
    }
    assert_eq!(
        report.files.iter().map(|f| f.bytes).sum::<u64>(),
        report.total_bytes
    );
    for ignored in [
        ".git",
        "target",
        "node_modules",
        "__pycache__",
        ".venv",
        ".scratch",
    ] {
        assert!(
            report.ignored.iter().any(|p| p == ignored),
            "{ignored} was not reported as ignored: {:?}",
            report.ignored
        );
        assert!(
            !workspace.join(ignored).exists(),
            "{ignored} was copied into the workspace"
        );
    }
    assert_eq!(report.ignored.len(), 6, "{:?}", report.ignored);
}

#[test]
fn a_workspace_inside_the_source_is_refused_before_anything_is_created() {
    let temp = project();
    let source = temp.path().join("project");
    let workspace = source.join("inside");

    let result = Sandbox::create(&source, &workspace);

    assert!(
        matches!(result, Err(SandboxError::Overlap { .. })),
        "{result:?}"
    );
    assert!(!workspace.exists(), "a refused workspace was left on disk");
}

#[test]
fn a_workspace_containing_the_source_is_refused() {
    let temp = project();
    let source = temp.path().join("project");

    let result = Sandbox::create(&source, temp.path());

    assert!(
        matches!(result, Err(SandboxError::Overlap { .. })),
        "{result:?}"
    );
    assert!(source.join("src/lib.rs").exists(), "the source was touched");
}

#[test]
fn a_workspace_under_an_ignored_directory_is_allowed_and_not_copied_into_itself() {
    let temp = project();
    let source = temp.path().join("project");
    let workspace = source.join(".aporia/investigations/inv-1/workspace");

    let (sandbox, report) = Sandbox::create(&source, &workspace).expect("allowed");

    assert!(
        sandbox
            .root()
            .starts_with(source.canonicalize().expect("source"))
    );
    assert!(
        report
            .files
            .iter()
            .all(|file| !file.path.starts_with(".aporia")),
        "the investigation directory was copied into its own workspace: {:?}",
        report.files
    );
    assert!(workspace.is_dir());
}

#[test]
fn an_existing_workspace_is_never_overwritten() {
    let temp = project();
    let source = temp.path().join("project");
    let workspace = temp.path().join("work");
    std::fs::create_dir_all(&workspace).expect("existing");

    let result = Sandbox::create(&source, &workspace);

    assert!(
        matches!(result, Err(SandboxError::WorkspaceExists(_))),
        "{result:?}"
    );
}

#[test]
fn limits_refuse_by_name_and_remove_the_partial_workspace() {
    let temp = project();
    let source = temp.path().join("project");
    let workspace = temp.path().join("work");

    let result = Sandbox::create_with_limits(
        &source,
        &workspace,
        CopyLimits {
            max_files: 2,
            max_bytes: u64::MAX,
            max_file_bytes: u64::MAX,
        },
    );

    assert!(
        matches!(
            result,
            Err(SandboxError::TooManyFiles { found: 3, limit: 2 })
        ),
        "{result:?}"
    );
    assert!(!workspace.exists(), "a failed copy left a workspace behind");
}

#[test]
fn an_oversized_file_is_left_out_and_named() {
    let temp = project();
    let source = temp.path().join("project");
    write(&source.join("data.bin"), &[7; 64]);
    let limits = CopyLimits {
        max_file_bytes: 40,
        ..CopyLimits::default()
    };

    let (sandbox, report) =
        Sandbox::create_with_limits(&source, &temp.path().join("work"), limits).expect("a copy");

    assert!(!sandbox.root().join("data.bin").exists());
    assert_eq!(report.left_out.len(), 1, "{report:?}");
    assert_eq!(report.left_out[0].path, "data.bin");
    assert!(report.left_out[0].reason.contains("64 bytes"), "{report:?}");
    assert!(report.files.iter().any(|file| file.path == "README.md"));
}

#[test]
fn total_bytes_are_enforced() {
    let temp = project();
    let source = temp.path().join("project");
    let workspace = temp.path().join("work");

    let result = Sandbox::create_with_limits(
        &source,
        &workspace,
        CopyLimits {
            max_files: usize::MAX,
            max_bytes: 20,
            max_file_bytes: u64::MAX,
        },
    );

    assert!(
        matches!(result, Err(SandboxError::TooManyBytes { .. })),
        "{result:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_link_is_kept_inside_the_project_and_never_followed_out_of_it() {
    use std::os::unix::fs::symlink;
    let temp = project();
    let source = temp.path().join("project");
    write(&source.join("docs/deep/page.md"), b"page\n");
    write(&temp.path().join("secret.txt"), b"secret\n");
    let link = |target: &str, name: &str| symlink(target, source.join(name)).expect("link");
    link("README.md", "CLAUDE.md");
    link("../../README.md", "docs/deep/up.md");
    link("docs/deep", "shortcut");
    link("..", "docs/round");
    // Out by a relative path, out and back in, out by an absolute one, to nothing, and into what is skipped.
    link("../secret.txt", "out.txt");
    link("../project/README.md", "around.md");
    link("/etc/hostname", "host");
    link("nowhere", "broken");
    link(".git/HEAD", "head");
    symlink(source.join("src/lib.rs"), source.join("absolute.rs")).expect("link");

    let (sandbox, report) = Sandbox::create(&source, &temp.path().join("work")).expect("a copy");

    let root = sandbox.root();
    for (link, file) in [
        ("CLAUDE.md", "README.md"),
        ("docs/deep/up.md", "README.md"),
        ("around.md", "README.md"),
        ("absolute.rs", "src/lib.rs"),
        ("shortcut/page.md", "docs/deep/page.md"),
        ("docs/round/README.md", "README.md"),
    ] {
        assert_eq!(
            root.join(link).canonicalize().expect(link),
            root.join(file),
            "{link}"
        );
    }
    let mut out: Vec<&str> = report
        .left_out
        .iter()
        .map(|entry| entry.path.as_str())
        .collect();
    out.sort_unstable();
    assert_eq!(out, ["broken", "head", "host", "out.txt"], "{report:?}");
    for name in out {
        assert!(
            std::fs::symlink_metadata(root.join(name)).is_err(),
            "{name}"
        );
    }
    assert!(report.files.iter().all(|file| file.path != "CLAUDE.md"));
}

#[test]
fn a_name_that_source_also_has_is_judged_by_what_is_there() {
    let temp = project();
    let source = temp.path().join("project");
    std::fs::remove_dir_all(source.join("target")).expect("remove");
    write(&source.join("src/target/index.js"), b"exports.x = 1\n");
    write(&source.join("lib/venv/__init__.py"), b"");
    write(&source.join("crate/Cargo.toml"), b"[package]\n");
    write(&source.join("crate/target/debug/x"), b"x");
    write(&source.join("my-env/pyvenv.cfg"), b"home = /usr/bin\n");
    write(&source.join("my-env/lib/numpy.py"), b"");

    let (_, report) = Sandbox::create(&source, &temp.path().join("work")).expect("a copy");

    let has = |path: &str| report.files.iter().any(|file| file.path == path);
    assert!(
        has("src/target/index.js") && has("lib/venv/__init__.py"),
        "{report:?}"
    );
    assert!(!has("crate/target/debug/x") && !has("my-env/lib/numpy.py"));
    for path in ["crate/target", "my-env"] {
        assert!(report.ignored.contains(&path.to_string()), "{report:?}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_named_like_an_ignored_directory_is_skipped_not_fatal() {
    let temp = project();
    let source = temp.path().join("project");
    let workspace = temp.path().join("work");
    // A symlinked virtual environment or dependency directory is common; neither the link nor what
    // it points at is copied, and the copy still succeeds.
    std::fs::remove_dir_all(source.join(".venv")).expect("replace the directory with a link");
    std::os::unix::fs::symlink("/nonexistent/venv", source.join(".venv")).expect("link");
    std::os::unix::fs::symlink("/etc", source.join(".mypy_cache")).expect("link");

    let (sandbox, report) = Sandbox::create(&source, &workspace).expect("the copy succeeds");

    assert!(report.ignored.contains(&".venv".to_string()), "{report:?}");
    assert!(
        report.ignored.contains(&".mypy_cache".to_string()),
        "{report:?}"
    );
    assert!(!sandbox.root().join(".venv").exists());
    assert!(!sandbox.root().join(".mypy_cache").exists());
    assert!(report.files.iter().all(|f| !f.path.contains("hostname")));
}

#[test]
fn an_installed_directory_is_copied_whole_and_a_copy_cut_short_is_not_taken_for_one() {
    let source = project();
    write(&source.path().join("node_modules/a/index.js"), b"a");
    let root = Temp::new("installed");
    let workspace = root.path().join("workspace");
    let (sandbox, _) = Sandbox::create(source.path(), &workspace).expect("copy");
    // What a session killed in the middle of the copy leaves behind.
    write(
        &workspace.join(".aporia-partial-node_modules/a/half.js"),
        b"",
    );
    assert!(!sandbox.has_installed("node_modules"));

    let tree = sandbox
        .copy_installed(source.path(), "node_modules")
        .expect("copied");

    assert_eq!((tree.files, tree.bytes), (1, 1));
    assert!(sandbox.has_installed("node_modules"));
    assert!(workspace.join("node_modules/a/index.js").is_file());
    assert!(!workspace.join("node_modules/a/half.js").exists());
    assert!(!workspace.join(".aporia-partial-node_modules").exists());
    sandbox.remove_installed("node_modules");
    assert!(!workspace.join("node_modules").exists());
    assert!(source.path().join("node_modules/a/index.js").is_file());
}

#[cfg(unix)]
#[test]
fn a_link_a_program_made_leads_neither_the_copy_nor_the_removal_out() {
    let source = project();
    write(&source.path().join("packages/a/package.json"), b"{}");
    write(
        &source.path().join("packages/a/node_modules/b/index.js"),
        b"b",
    );
    let root = Temp::new("led-out");
    let workspace = root.path().join("workspace");
    let (sandbox, _) = Sandbox::create(source.path(), &workspace).expect("copy");
    let relative = "packages/a/node_modules";
    // The program that ran put the person's own project in the place of the copy's.
    std::fs::remove_dir_all(workspace.join("packages/a")).expect("remove");
    std::os::unix::fs::symlink(
        source.path().join("packages/a"),
        workspace.join("packages/a"),
    )
    .expect("link");

    assert!(sandbox.copy_installed(source.path(), relative).is_err());
    assert!(!sandbox.has_installed(relative));
    sandbox.remove_installed(relative);

    assert!(
        source
            .path()
            .join("packages/a/node_modules/b/index.js")
            .is_file(),
        "the person's own directory was deleted through a link"
    );
}
