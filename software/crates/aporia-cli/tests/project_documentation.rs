//! An answer to an edit quotes what the project's own documentation says about the names in it (#166), through
//! the real binary.

mod common;
use common::Temp;
mod scripted;
use scripted::investigate;

const SECONDS: &str = "import math\n\ndef seconds(ms, max_points):\n    return math.floor(ms / 10 ** (3 - max_points)) / 10 ** max_points\n";
const README: &str = "# seconds\n\nShow a time.\n\n## max_points\n\nThe most decimals to show.\n\nThis does not round any numbers.\n\n## Licence\n\nMIT\n";

fn edit(path: &str, old: &str, new: &str) -> (&'static str, String) {
    (
        "edit_file",
        format!(r#"{{"path":"{path}","old_text":"{old}","new_text":"{new}"}}"#),
    )
}

#[test]
fn a_change_is_answered_with_what_the_readme_says_about_it_once_and_the_report_has_it() {
    let temp = Temp::new("documented");
    let project = temp.path().join("project");
    std::fs::create_dir_all(&project).expect("directory");
    std::fs::write(project.join("seconds.py"), SECONDS).expect("file");
    std::fs::write(project.join("README.md"), README).expect("file");
    let notes =
        r###"{"path":"./NOTES.md","content":"## min_points\n\nWhat the agent thinks of it.\n"}"###;
    let ended = investigate(
        &project,
        &[],
        &[
            edit("seconds.py", "math.floor(ms / 10", "round(ms / 10"),
            edit("seconds.py", "round(ms / 10", "round(1 + ms / 10"),
            ("write_file", notes.to_string()),
            edit(
                "seconds.py",
                "ms, max_points",
                "ms, max_points, min_points=0",
            ),
        ],
    );
    let edits = ended.read("edit_file");
    assert_eq!(edits.len(), 3, "{:?}", ended.results);
    let quote = "README.md:7, on `max_points`:\n> The most decimals to show.\n> This does not round any numbers.\n";
    let (said, diff) = edits[0].split_once("--- a/seconds.py").expect("a diff");
    assert!(
        said.contains("goes against it is not a fix:\n") && said.contains(quote),
        "{said}"
    );
    assert!(diff.contains("+    return round("), "{diff}");
    // Not a second time, and never the agent's own words.
    assert!(!edits[1].contains("documentation"), "{}", edits[1]);
    assert!(!edits[2].contains("documentation"), "{}", edits[2]);
    assert!(
        ended.report.contains(&format!(
            "What the project's documentation says about what was changed:\n\n{quote}"
        )),
        "{}",
        ended.report
    );
    assert_eq!(ended.journal.matches("\"documentation.quoted\"").count(), 1);
}
