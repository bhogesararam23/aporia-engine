//! The report says which files the model read, and how much of each (#172), through the real binary.

mod common;
use common::Temp;
mod scripted;
use scripted::investigate;

#[test]
fn a_changed_file_that_was_hardly_read_is_named_on_the_screen_and_in_the_report() {
    let temp = Temp::new("read");
    let project = temp.path().join("project");
    std::fs::create_dir_all(&project).expect("directory");
    let long: Vec<String> = (1..=200).map(|n| format!("value_{n} = {n}\n")).collect();
    std::fs::write(project.join("long.py"), long.concat()).expect("file");
    std::fs::write(project.join("short.py"), "a = 1\nb = 2\n").expect("file");
    std::fs::write(project.join("README.md"), "`value_7` is seven.\n").expect("file");
    let edit = |file: &str, old: &str, new: &str| {
        (
            "edit_file",
            format!(r#"{{"path":"{file}","old_text":"{old}","new_text":"{new}"}}"#),
        )
    };

    let ended = investigate(
        &project,
        &[],
        &[
            (
                "read_file_range",
                r#"{"path":"long.py","start_line":1,"end_line":10}"#.to_string(),
            ),
            ("read_file", r#"{"path":"short.py"}"#.to_string()),
            edit("long.py", "value_7 = 7", "value_7 = 8"),
            edit("short.py", "a = 1", "a = 3"),
        ],
    );

    let line = "- `long.py`: changed, and the model read 10 of 200 lines\n";
    assert!(
        ended
            .ran
            .stdout
            .contains(&format!("changed without reading all of it:\n{line}")),
        "{}",
        ended.ran.stdout
    );
    assert!(
        ended.report.contains(&format!(
            "\n## What the model read\n\n{line}- `short.py` (changed): all of it\n"
        )),
        "{}",
        ended.report
    );
    // What it did not open is not in the account, and the report does not claim that it was read.
    assert!(!ended.report.contains("`README.md`: "), "{}", ended.report);
}
