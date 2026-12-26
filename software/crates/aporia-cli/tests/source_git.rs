//! The Git tool runs in the original project, which its view makes read-only: the self-test of a view must expect
//! exactly that, and not that every command can write where it runs.

mod common;
use common::Temp;
mod scripted;
use scripted::investigate;

fn git(project: &std::path::Path, words: &[&str]) -> bool {
    std::process::Command::new("git")
        .current_dir(project)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(words)
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn the_history_of_the_project_is_readable_in_the_enforced_view() {
    if !common::view_expected() {
        eprintln!("skipped: this machine builds no enforced view");
        return;
    }
    let temp = Temp::new("source-git");
    let project = temp.path().join("project");
    std::fs::create_dir_all(&project).expect("directory");
    std::fs::write(project.join("a.txt"), "a\n").expect("file");
    if !(git(&project, &["init", "-q"])
        && git(&project, &["add", "a.txt"])
        && git(&project, &["commit", "-q", "-m", "the first one"]))
    {
        eprintln!("skipped: this machine has no git");
        return;
    }

    reads_the_history(&project);
    // The same project by another name, as every project below `/var` or `/tmp` on macOS is.
    #[cfg(unix)]
    {
        let link = temp.path().join("link");
        std::os::unix::fs::symlink(&project, &link).expect("link");
        reads_the_history(&link);
    }
}

fn reads_the_history(project: &std::path::Path) {
    let ended = investigate(
        project,
        &[],
        &[("source_git", r#"{"query":"log"}"#.to_string())],
    );
    let said = ended.read("source_git")[0];
    assert!(said.contains("the first one"), "{said}");
}
