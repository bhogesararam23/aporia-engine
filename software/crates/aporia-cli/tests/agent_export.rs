//! The export verb through the real application: a person authorises the write, the patch
//! round-trips through git, the record stays verifiable, and a refusal writes nothing.

use aporia_cli::agent;
use aporia_cli::run::Exit;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

mod common;
use common::Temp;

fn aporia() -> Command {
    Command::new(env!("CARGO_BIN_EXE_aporia"))
}

fn project(tag: &str) -> Temp {
    let source = Temp::new(tag);
    fs::write(source.path().join("rule.txt"), b"original line\n").expect("file");
    source
}

const PLAN: &str = r#"{"objective":"improve the rule","gaps":[{"id":"G1","title":"the rule is wrong","priority":"high","why":"it says original","condition":"no test checks it","evidence":["F1"]}],"tasks":[{"id":"T1","title":"fix the rule","question":"does the fix hold?","gap_ids":["G1"],"depends_on":[],"method":"edit","expected_evidence":"a patch","success_criteria":"the patch applies","estimated_cost":"a second","risk":"none"}],"scope":{"allow_exec":[],"allow_write":true,"max_turns":8,"max_tool_calls":16,"timeout_ms":60000},"success_criteria":"the change is exportable"}"#;

fn transcript_with_change(path: &Path) {
    let responses = format!(
        r#"[
        {{"content":null,"tool_calls":[{{"id":"call-plan","name":"propose_plan","arguments":{PLAN}}}] }},
        {{"content":null,"tool_calls":[{{"id":"call-write","name":"write_file","arguments":{{"path":"rule.txt","content":"fixed line\n"}}}}] }},
        {{"content":null,"tool_calls":[{{"id":"call-finish","name":"finish","arguments":{{"summary":"done","next_steps":[],"unresolved":[]}}}}] }}
    ]"#
    );
    fs::write(
        path,
        format!("{{\"note\":\"test\",\"responses\":{responses}}}"),
    )
    .expect("transcript");
}

fn finish_only(path: &Path) {
    fs::write(
        path,
        r#"{"note":"test","responses":[{"content":null,"tool_calls":[{"id":"call-finish","name":"finish","arguments":{"summary":"done","next_steps":[],"unresolved":[]}}]}]}"#,
    )
    .expect("transcript");
}

/// Run a batch investigation to completion and return its record directory.
fn finished_record(source: &Temp, workdir: &Temp, transcript: &Path) -> PathBuf {
    let flags: Vec<String> = vec![
        source.path().display().to_string(),
        "--objective".to_string(),
        "improve the rule".to_string(),
        "--provider".to_string(),
        format!("scripted:{}", transcript.display()),
        "--allow-write".to_string(),
        "--workdir".to_string(),
        workdir.path().display().to_string(),
        "--batch".to_string(),
    ];
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let exit = agent::command(&flags, &mut out, &mut err);
    assert!(
        matches!(exit, Exit::Clean | Exit::Suspicious),
        "stderr: {}",
        String::from_utf8_lossy(&err)
    );
    let mut records: Vec<PathBuf> = fs::read_dir(workdir.path())
        .expect("records")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    records.sort();
    assert_eq!(records.len(), 1);
    records.remove(0)
}

#[test]
fn an_authorised_export_round_trips_and_keeps_the_record_verifiable() {
    let source = project("src1");
    let workdir = Temp::new("work1");
    let transcript = workdir.path().join("t.json");
    transcript_with_change(&transcript);
    let root = finished_record(&source, &workdir, &transcript);

    let out_dir = Temp::new("out1");
    let patch_path = out_dir.path().join("change.patch");
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let exit = agent::command(
        &[
            "export".to_string(),
            root.display().to_string(),
            "--out".to_string(),
            patch_path.display().to_string(),
            "--yes".to_string(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(
        exit,
        Exit::Clean,
        "stderr: {}",
        String::from_utf8_lossy(&err)
    );
    let patch = fs::read_to_string(&patch_path).expect("patch");
    assert!(patch.contains("-original line"), "{patch}");
    assert!(patch.contains("+fixed line"), "{patch}");

    // The record still verifies: the manifest was refreshed to the new head.
    aporia_agent::verify_record(&root).expect("the record verifies after export");
    let journal = fs::read_to_string(root.join("journal.jsonl")).expect("journal");
    assert!(
        journal.contains("\"kind\":\"changeset.exported\""),
        "{journal}"
    );
    assert!(journal.contains("\"by\":\"cli\""), "{journal}");

    // The patch applies to a pristine copy and reproduces the workspace bytes.
    if Command::new("git").arg("--version").output().is_ok() {
        let target = out_dir.path().join("target");
        fs::create_dir_all(&target).expect("dir");
        fs::copy(source.path().join("rule.txt"), target.join("rule.txt")).expect("copy");
        let applied = Command::new("git")
            .args(["-c", "core.autocrlf=false", "apply"])
            .arg(&patch_path)
            .current_dir(&target)
            .output()
            .expect("git apply");
        assert!(
            applied.status.success(),
            "git apply: {}",
            String::from_utf8_lossy(&applied.stderr)
        );
        assert_eq!(
            fs::read(target.join("rule.txt")).expect("file"),
            fs::read(root.join("workspace/rule.txt")).expect("file"),
            "the exported patch did not reproduce the workspace"
        );
    }
}

#[test]
fn a_refused_export_writes_nothing_and_journals_nothing() {
    let source = project("src2");
    let workdir = Temp::new("work2");
    let transcript = workdir.path().join("t.json");
    transcript_with_change(&transcript);
    let root = finished_record(&source, &workdir, &transcript);

    let out_dir = Temp::new("out2");
    let patch_path = out_dir.path().join("change.patch");
    let mut child = aporia()
        .args(["agent", "export"])
        .arg(&root)
        .arg("--out")
        .arg(&patch_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(b"n\n")
        .expect("answer");
    drop(child.stdin.take());
    let out = child.wait_with_output().expect("wait");
    assert_eq!(out.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("refused"),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(
        !patch_path.exists(),
        "the patch was written without approval"
    );
    let journal = fs::read_to_string(root.join("journal.jsonl")).expect("journal");
    assert!(
        !journal.contains("\"kind\":\"changeset.exported\""),
        "{journal}"
    );
}

#[test]
fn a_record_without_changes_says_there_is_nothing_to_export() {
    let source = project("src3");
    let workdir = Temp::new("work3");
    let transcript = workdir.path().join("t.json");
    finish_only(&transcript);
    let root = finished_record(&source, &workdir, &transcript);
    let out_dir = Temp::new("out3");
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let exit = agent::command(
        &[
            "export".to_string(),
            root.display().to_string(),
            "--out".to_string(),
            out_dir.path().join("p.patch").display().to_string(),
            "--yes".to_string(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(exit, Exit::Clean);
    assert!(
        String::from_utf8_lossy(&out).contains("nothing to export"),
        "{}",
        String::from_utf8_lossy(&out)
    );
}

#[test]
fn a_destination_inside_the_source_is_refused() {
    let source = project("src4");
    let workdir = Temp::new("work4");
    let transcript = workdir.path().join("t.json");
    transcript_with_change(&transcript);
    let root = finished_record(&source, &workdir, &transcript);
    let inside = source.path().join("p.patch");
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let exit = agent::command(
        &[
            "export".to_string(),
            root.display().to_string(),
            "--out".to_string(),
            inside.display().to_string(),
            "--yes".to_string(),
        ],
        &mut out,
        &mut err,
    );
    assert_eq!(exit, Exit::Usage);
    assert!(!inside.exists(), "the source was written");
}

/// Run `aporia agent export` in-process with the given extra flags and return the exit and both
/// streams.
fn export(root: &Path, destination: &Path, extra: &[&str]) -> (Exit, String, String) {
    let mut flags = vec![
        "export".to_string(),
        root.display().to_string(),
        "--out".to_string(),
        destination.display().to_string(),
    ];
    flags.extend(extra.iter().map(ToString::to_string));
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let exit = agent::command(&flags, &mut out, &mut err);
    (
        exit,
        String::from_utf8_lossy(&out).to_string(),
        String::from_utf8_lossy(&err).to_string(),
    )
}

fn recorded(tag: &str) -> (Temp, Temp, PathBuf) {
    let source = project(&format!("src-{tag}"));
    let workdir = Temp::new(&format!("work-{tag}"));
    let transcript = workdir.path().join("t.json");
    transcript_with_change(&transcript);
    let root = finished_record(&source, &workdir, &transcript);
    (source, workdir, root)
}

#[cfg(unix)]
#[test]
fn a_destination_that_is_a_link_into_the_source_is_refused_and_the_source_is_untouched() {
    // `--out` is a link to a file in the project. Only the parent of the destination used to be
    // resolved, so the check passed and the write went through the link into the source.
    let (source, _workdir, root) = recorded("link");
    let target = source.path().join("rule.txt");
    let out_dir = Temp::new("out-link");
    let link = out_dir.path().join("latest.patch");
    std::os::unix::fs::symlink(&target, &link).expect("link");

    for extra in [&["--yes"][..], &["--yes", "--force"][..]] {
        let (exit, _out, err) = export(&root, &link, extra);
        assert_eq!(exit, Exit::Usage, "{extra:?}: {err}");
        assert!(err.contains("symbolic link"), "{extra:?}: {err}");
        assert_eq!(
            fs::read_to_string(&target).expect("source"),
            "original line\n",
            "{extra:?}: the source project was written through the link"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_destination_that_is_a_dangling_link_is_refused_too() {
    let (_source, _workdir, root) = recorded("dangling");
    let out_dir = Temp::new("out-dangling");
    let link = out_dir.path().join("latest.patch");
    std::os::unix::fs::symlink(out_dir.path().join("nowhere"), &link).expect("link");
    let (exit, _out, err) = export(&root, &link, &["--yes", "--force"]);
    assert_eq!(exit, Exit::Usage, "{err}");
    assert!(
        !out_dir.path().join("nowhere").exists(),
        "the link was followed"
    );
}

#[test]
fn an_existing_file_is_not_replaced_unless_told_to_and_the_prompt_says_so() {
    let (_source, _workdir, root) = recorded("exists");
    let out_dir = Temp::new("out-exists");
    let destination = out_dir.path().join("change.patch");
    fs::write(&destination, b"precious\n").expect("existing file");

    // `--yes` alone does not overwrite: a script must not clobber a file silently.
    let (exit, _out, err) = export(&root, &destination, &["--yes"]);
    assert_eq!(exit, Exit::Usage, "{err}");
    assert!(err.contains("already exists"), "{err}");
    assert!(err.contains("--force"), "{err}");
    assert_eq!(fs::read(&destination).expect("file"), b"precious\n");

    // With `--force` it is replaced, and nothing is left beside it.
    let (exit, _out, err) = export(&root, &destination, &["--yes", "--force"]);
    assert_eq!(exit, Exit::Clean, "{err}");
    let patch = fs::read_to_string(&destination).expect("patch");
    assert!(patch.contains("+fixed line"), "{patch}");
    let names: Vec<String> = fs::read_dir(out_dir.path())
        .expect("dir")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(names, vec!["change.patch".to_string()], "{names:?}");
}

#[test]
fn the_confirmation_names_a_file_that_will_be_replaced() {
    let (_source, _workdir, root) = recorded("prompt");
    let out_dir = Temp::new("out-prompt");
    let destination = out_dir.path().join("change.patch");
    fs::write(&destination, b"old\n").expect("existing file");
    let mut child = aporia()
        .args(["agent", "export"])
        .arg(&root)
        .arg("--out")
        .arg(&destination)
        .arg("--force")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn");
    child
        .stdin
        .as_mut()
        .expect("stdin")
        .write_all(b"n\n")
        .expect("answer");
    drop(child.stdin.take());
    let out = child.wait_with_output().expect("wait");
    let shown = String::from_utf8_lossy(&out.stdout);
    assert!(shown.contains("(exists, will be replaced)"), "{shown}");
    assert_eq!(fs::read(&destination).expect("file"), b"old\n", "refused");
}

#[cfg(unix)]
#[test]
fn replacing_a_file_never_writes_into_another_name_of_the_same_file() {
    // A hard link from the destination to a project file: writing in place would rewrite the
    // project. Replacing by rename swaps the directory entry and leaves the project file alone.
    let (source, _workdir, root) = recorded("hard");
    let out_dir = Temp::new("out-hard");
    let destination = out_dir.path().join("change.patch");
    fs::hard_link(source.path().join("rule.txt"), &destination).expect("hard link");
    let (exit, _out, err) = export(&root, &destination, &["--yes", "--force"]);
    assert_eq!(exit, Exit::Clean, "{err}");
    assert_eq!(
        fs::read_to_string(source.path().join("rule.txt")).expect("source"),
        "original line\n"
    );
    assert!(
        fs::read_to_string(&destination)
            .expect("patch")
            .contains("+fixed line")
    );
}

#[test]
fn a_parent_directory_that_cannot_be_created_is_reported_by_name() {
    let (_source, _workdir, root) = recorded("parent");
    let out_dir = Temp::new("out-parent");
    // A regular file where a directory is needed.
    fs::write(out_dir.path().join("blocker"), b"x").expect("file");
    let destination = out_dir
        .path()
        .join("blocker")
        .join("nested")
        .join("p.patch");
    let (exit, _out, err) = export(&root, &destination, &["--yes"]);
    assert_eq!(exit, Exit::Input, "{err}");
    assert!(err.contains("cannot create"), "{err}");
    assert!(err.contains("blocker"), "{err}");
}

/// `aporia agent report <record>`: exit status, stdout and stderr.
fn report(root: &Path) -> (Exit, String, String) {
    let mut out: Vec<u8> = Vec::new();
    let mut err: Vec<u8> = Vec::new();
    let exit = agent::command(
        &["report".to_string(), root.display().to_string()],
        &mut out,
        &mut err,
    );
    (
        exit,
        String::from_utf8_lossy(&out).to_string(),
        String::from_utf8_lossy(&err).to_string(),
    )
}

#[test]
fn the_report_says_what_was_verified_and_names_the_derived_file_it_checked() {
    let (_source, _workdir, root) = recorded("report-ok");
    let (exit, out, err) = report(&root);
    assert_eq!(exit, Exit::Clean, "{err}");
    assert!(
        out.contains("verified journal chain, manifest head and event count, report.md"),
        "{out}"
    );
    assert!(!out.contains("NOT verified"), "{out}");
}

#[test]
fn a_report_edited_after_the_investigation_is_an_integrity_failure_not_printed_as_verified() {
    let (_source, _workdir, root) = recorded("report-edit");
    let path = root.join("report.md");
    let mut text = fs::read_to_string(&path).expect("report");
    text.push_str("\nFAKE FINDING: everything is fine\n");
    fs::write(&path, text).expect("edit");
    let (exit, out, err) = report(&root);
    assert_eq!(exit, Exit::Integrity, "{out}{err}");
    assert!(err.contains("report.md"), "{err}");
    assert!(err.contains("changed after"), "{err}");
    assert!(
        !out.contains("FAKE FINDING"),
        "the tampered text was printed: {out}"
    );
}

#[test]
fn the_report_cross_checks_recorded_edits_against_the_workspace() {
    let (_source, _workdir, root) = recorded("report-workspace");
    let (exit, out, err) = report(&root);
    assert_eq!(exit, Exit::Clean, "{err}");
    assert!(
        out.contains("workspace: all 1 recorded edit(s) match the files on disk"),
        "{out}"
    );
}

#[test]
fn a_workspace_file_that_no_longer_matches_its_recorded_edit_is_named_not_called_verified() {
    let (_source, _workdir, root) = recorded("report-workspace-edit");
    fs::write(root.join("workspace/rule.txt"), b"something else\n").expect("edit");
    let (exit, out, err) = report(&root);
    // The journal and the derived files still verify, so the report is still printed; the
    // workspace line says what is wrong and that the record cannot say why.
    assert_eq!(exit, Exit::Clean, "{err}");
    assert!(
        out.contains("workspace: 1 of 1 recorded edit(s) do NOT match the files on disk"),
        "{out}"
    );
    assert!(out.contains("rule.txt (differs)"), "{out}");
    assert!(!out.contains("all 1 recorded edit(s) match"), "{out}");
}

#[test]
fn the_summary_file_is_covered_by_the_manifest_too() {
    let (_source, _workdir, root) = recorded("summary-edit");
    let path = root.join("investigation.json");
    let text = fs::read_to_string(&path).expect("summary");
    fs::write(&path, text.replace("\"completed\"", "\"cancelled\"")).expect("edit");
    let (exit, _out, err) = report(&root);
    assert_eq!(exit, Exit::Integrity, "{err}");
    assert!(err.contains("investigation.json"), "{err}");
}

/// A way to damage a file: new bytes, or `None` to delete it.
type Mutation = fn(&[u8]) -> Option<Vec<u8>>;

#[test]
fn altering_or_deleting_the_baseline_or_the_facts_is_an_integrity_failure() {
    // `sandbox.json` is the baseline every "the original was not changed" claim and the export diff
    // rest on, and `inspection.json` holds the facts (`F1`, `F2`) that plans and findings cite. Both
    // used to be accepted in any state: flipped, truncated, emptied, deleted or appended to.
    for file in ["sandbox.json", "inspection.json"] {
        let mutations: [(&str, Mutation); 5] = [
            ("flip two bits", |b| {
                let mut b = b.to_vec();
                b[0] ^= 0x01;
                let last = b.len() - 2;
                b[last] ^= 0x01;
                Some(b)
            }),
            ("truncate to half", |b| Some(b[..b.len() / 2].to_vec())),
            ("empty", |_| Some(Vec::new())),
            ("delete", |_| None),
            ("append a line", |b| {
                let mut b = b.to_vec();
                b.extend_from_slice(b"\n{}\n");
                Some(b)
            }),
        ];
        for (name, mutate) in mutations {
            let (_source, _workdir, root) = recorded("covered");
            let path = root.join(file);
            let original = fs::read(&path).expect(file);
            match mutate(&original) {
                Some(bytes) => fs::write(&path, bytes).expect("write"),
                None => fs::remove_file(&path).expect("remove"),
            }
            let (exit, _out, err) = report(&root);
            assert_eq!(exit, Exit::Integrity, "agent report, {file}, {name}: {err}");
            assert!(err.contains(file), "{file}, {name}: {err}");
        }
    }
}

#[test]
fn an_untouched_record_lists_every_covered_file_as_verified() {
    let (_source, _workdir, root) = recorded("all-covered");
    let (exit, out, err) = report(&root);
    assert_eq!(exit, Exit::Clean, "{err}");
    assert!(
        out.contains("event count, report.md, investigation.json, sandbox.json, inspection.json"),
        "{out}"
    );
    assert!(!out.contains("NOT verified"), "{out}");
}

#[test]
fn a_record_written_before_the_two_files_were_covered_still_verifies_and_says_so() {
    let (_source, _workdir, root) = recorded("covered-old");
    let manifest_path = root.join("manifest.json");
    let manifest =
        aporia_store::Json::parse(&fs::read_to_string(&manifest_path).expect("manifest"))
            .expect("json");
    let aporia_store::Json::Obj(fields) = manifest else {
        panic!("the manifest is an object");
    };
    let rewritten: Vec<_> = fields
        .into_iter()
        .map(|(name, value)| match (name.as_str(), value) {
            ("derived", aporia_store::Json::Obj(derived)) => (
                name,
                aporia_store::Json::Obj(
                    derived
                        .into_iter()
                        .filter(|(key, _)| key != "sandbox_sha256" && key != "inspection_sha256")
                        .collect(),
                ),
            ),
            (_, value) => (name, value),
        })
        .collect();
    fs::write(
        &manifest_path,
        aporia_store::Json::Obj(rewritten).to_pretty(),
    )
    .expect("rewrite");
    let (exit, out, err) = report(&root);
    assert_eq!(exit, Exit::Clean, "{err}");
    assert!(
        out.contains("event count, report.md, investigation.json\n"),
        "{out}"
    );
    assert!(
        out.contains("NOT verified: sandbox.json, inspection.json (this record's manifest does not cover them)"),
        "{out}"
    );
}

#[test]
fn a_record_whose_manifest_does_not_cover_the_report_says_the_report_is_not_verified() {
    // Records written before the manifest carried derived-file digests are still readable; the
    // output must not present their report as verified.
    let (_source, _workdir, root) = recorded("report-old");
    let manifest_path = root.join("manifest.json");
    let manifest =
        aporia_store::Json::parse(&fs::read_to_string(&manifest_path).expect("manifest"))
            .expect("json");
    let aporia_store::Json::Obj(fields) = manifest else {
        panic!("the manifest is an object");
    };
    let without: Vec<_> = fields
        .into_iter()
        .filter(|(name, _)| name != "derived")
        .collect();
    fs::write(&manifest_path, aporia_store::Json::Obj(without).to_pretty()).expect("rewrite");
    let (exit, out, err) = report(&root);
    assert_eq!(exit, Exit::Clean, "{err}");
    assert!(out.contains("NOT verified: report.md"), "{out}");
    assert!(
        !out.contains("event count, report.md"),
        "an unverified report was listed as verified: {out}"
    );
}

#[cfg(unix)]
#[test]
fn a_destination_below_a_link_to_the_source_is_refused_even_when_its_directories_do_not_exist() {
    // `--out LINK/a/b/p.patch` where LINK points into the project and `a/b` do not exist yet. The
    // command used to resolve only the destination's immediate parent, which did not exist, so it
    // compared the unresolved path, called it outside, and creating the directories wrote through
    // the link into the source. The tool and the command now share one containment rule.
    let (source, _workdir, root) = recorded("deep-link");
    let out_dir = Temp::new("out-deep-link");
    let link = out_dir.path().join("elsewhere");
    std::os::unix::fs::symlink(source.path(), &link).expect("link");
    let destination = link.join("a").join("b").join("p.patch");
    let (exit, _out, err) = export(&root, &destination, &["--yes", "--force"]);
    assert_eq!(exit, Exit::Usage, "{err}");
    assert!(
        !source.path().join("a").exists(),
        "directories were created inside the source through the link"
    );
}

fn diff(root: &Path) -> (Exit, String, String) {
    let (mut out, mut err): (Vec<u8>, Vec<u8>) = (Vec::new(), Vec::new());
    let exit = agent::command(
        &["diff".to_string(), root.display().to_string()],
        &mut out,
        &mut err,
    );
    (
        exit,
        String::from_utf8(out).expect("text"),
        String::from_utf8(err).expect("text"),
    )
}

const CHANGE: &str =
    "--- a/rule.txt\n+++ b/rule.txt\n@@ -1,1 +1,1 @@\n-original line\n+fixed line\n";

/// The patch is what the investigation changed. It used to be the difference from the project as it is
/// now, so a line the person edited afterwards was taken out again by the patch (#152).
#[test]
fn an_edit_the_person_makes_afterwards_is_not_part_of_the_patch() {
    let (source, _workdir, root) = recorded("later-edit");
    fs::write(source.path().join("rule.txt"), b"my own line\n").expect("edit");

    let (exit, shown, notes) = diff(&root);
    assert_eq!((exit, shown.as_str()), (Exit::Clean, CHANGE), "{notes}");
    assert!(
        notes.contains("`rule.txt` in the project has changed since"),
        "{notes}"
    );

    let out = Temp::new("later-edit-out");
    let patch = out.path().join("change.patch");
    let (exit, shown, _) = export(&root, &patch, &["--yes"]);
    assert_eq!(exit, Exit::Clean);
    assert!(shown.contains("has changed since"), "{shown}");
    assert_eq!(fs::read_to_string(&patch).expect("patch"), CHANGE);
}

#[test]
fn the_patch_does_not_need_the_project() {
    let (source, _workdir, root) = recorded("gone");
    fs::remove_file(source.path().join("rule.txt")).expect("remove");
    let (exit, shown, notes) = diff(&root);
    assert_eq!((exit, shown.as_str()), (Exit::Clean, CHANGE), "{notes}");
}

/// A record from before the originals were kept: the project's file serves while it is still the one that
/// was copied, and is refused by name when it is not.
#[test]
fn an_older_record_uses_the_project_only_while_it_is_the_same_file() {
    let (source, _workdir, root) = recorded("older");
    fs::remove_dir_all(root.join("originals")).expect("an older record has none");
    let (exit, shown, notes) = diff(&root);
    assert_eq!((exit, shown.as_str()), (Exit::Clean, CHANGE), "{notes}");

    fs::write(source.path().join("rule.txt"), b"my own line\n").expect("edit");
    let (exit, shown, notes) = diff(&root);
    assert_eq!((exit, shown.as_str()), (Exit::Input, ""), "{notes}");
    assert!(notes.contains("`rule.txt`"), "{notes}");
    let out = Temp::new("older-out");
    let patch = out.path().join("change.patch");
    let (exit, _, notes) = export(&root, &patch, &["--yes"]);
    assert_eq!(exit, Exit::Input, "{notes}");
    assert!(
        !patch.exists(),
        "a patch was written against the wrong file"
    );
}

/// Bytes put in the record under an original's name are not the original.
#[test]
fn an_altered_original_is_not_used() {
    let (source, _workdir, root) = recorded("altered");
    fs::remove_file(source.path().join("rule.txt")).expect("remove");
    let kept = fs::read_dir(root.join("originals"))
        .expect("originals")
        .next()
        .expect("one original")
        .expect("entry")
        .path();
    fs::write(kept, b"something else\n").expect("alter");
    let (exit, shown, notes) = diff(&root);
    assert_eq!((exit, shown.as_str()), (Exit::Input, ""), "{notes}");
}
