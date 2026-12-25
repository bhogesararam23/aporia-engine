//! The documentation is checked like the code: a link leads somewhere, a picture is there, the index
//! lists every page, and a flag that is written down is one the program has.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository")
}

/// The pages a person reads: everything but the records of live runs, which hold what a model wrote.
fn pages() -> Vec<PathBuf> {
    let root = repository();
    let mut found = Vec::new();
    let mut open = vec![
        root.join("documentation"),
        root.join(".github"),
        root.join("software/examples"),
        root.join("software/benchmarks/results"),
    ];
    for entry in std::fs::read_dir(&root).expect("root").flatten() {
        found.push(entry.path());
    }
    while let Some(directory) = open.pop() {
        for entry in std::fs::read_dir(&directory).expect("directory").flatten() {
            let path = entry.path();
            if path.is_dir() && !directory.ends_with("live-model") {
                open.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.retain(|path| path.extension().is_some_and(|extension| extension == "md"));
    found.sort();
    assert!(found.len() > 20, "{found:?}");
    found
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The lines outside fenced code, and those inside.
fn split_fences(text: &str) -> (Vec<&str>, Vec<&str>) {
    let (mut prose, mut code, mut fenced) = (Vec::new(), Vec::new(), false);
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if fenced {
            code.push(line);
        } else {
            prose.push(line);
        }
    }
    (prose, code)
}

/// The anchors GitHub gives a page's headings.
fn anchors(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in split_fences(text).0 {
        let heading = line.trim_start_matches('#');
        if heading.len() == line.len() || !heading.starts_with(' ') {
            continue;
        }
        let slug: String = heading
            .trim()
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect();
        let mut name = slug.clone();
        let mut again = 1;
        while !found.insert(name.clone()) {
            name = format!("{slug}-{again}");
            again += 1;
        }
    }
    found
}

/// The targets of `[text](target)`, `![text](target)`, `src="target"` and `href="target"`.
fn targets(text: &str) -> Vec<String> {
    let prose = split_fences(text).0.join("\n");
    let mut found = Vec::new();
    for (start, end) in [
        ("](", ')'),
        ("src=\"", '"'),
        ("srcset=\"", '"'),
        ("href=\"", '"'),
    ] {
        for piece in prose.split(start).skip(1) {
            let target = piece.split(end).next().unwrap_or_default();
            found.push(target.split(" \"").next().unwrap_or_default().to_string());
        }
    }
    found
}

#[test]
fn every_relative_link_and_picture_leads_somewhere() {
    let mut broken = Vec::new();
    let mut checked = 0;
    for page in pages() {
        let text = read(&page);
        for target in targets(&text) {
            if target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            // A link from the repository into GitHub's own pages, such as `../../releases`.
            if target.starts_with("../../releases") {
                continue;
            }
            checked += 1;
            let (file, anchor) = target.split_once('#').unwrap_or((&target, ""));
            let place = if file.is_empty() {
                page.clone()
            } else {
                page.parent().expect("a directory").join(file)
            };
            let whole = place.exists()
                && (anchor.is_empty()
                    || !place.is_file()
                    || anchors(&read(&place)).contains(anchor));
            if !whole {
                broken.push(format!("{}: {target}", page.display()));
            }
        }
    }
    assert!(checked > 100, "only {checked} links were found");
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn every_picture_is_described_and_used() {
    let mut used = String::new();
    for page in pages() {
        let text = read(&page);
        assert!(
            !split_fences(&text).0.join("\n").contains("![]("),
            "{}: a picture without a description",
            page.display()
        );
        used.push_str(&text);
    }
    for picture in std::fs::read_dir(repository().join("documentation/media"))
        .expect("media")
        .flatten()
    {
        let name = picture.file_name().to_string_lossy().into_owned();
        assert!(
            used.contains(&format!("media/{name}")),
            "no page shows {name}"
        );
    }
}

#[test]
fn the_index_lists_every_page() {
    let index = read(&repository().join("documentation/README.md"));
    for page in std::fs::read_dir(repository().join("documentation"))
        .expect("documentation")
        .flatten()
    {
        let name = page.file_name().to_string_lossy().into_owned();
        assert!(
            Path::new(&name).extension().is_none_or(|e| e != "md")
                || name == "README.md"
                || index.contains(&format!("]({name}")),
            "documentation/README.md does not list {name}"
        );
    }
}

/// The `--flags` a text names.
fn flags(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|word| {
            word.strip_prefix("--")
                .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_lowercase()))
        })
        .map(str::to_string)
        .collect()
}

fn help() -> String {
    [
        vec!["help"],
        vec!["agent", "--help"],
        vec!["doctor", "--help"],
        vec!["demo", "--help"],
        vec!["sandbox", "--help"],
        vec!["investigate", "--help"],
        vec!["bench"],
    ]
    .into_iter()
    .map(|arguments| {
        let shown = Command::new(env!("CARGO_BIN_EXE_aporia"))
            .args(&arguments)
            .output()
            .expect("aporia");
        String::from_utf8_lossy(&[shown.stdout, shown.stderr].concat()).into_owned()
    })
    .collect()
}

/// The command-line reference has every flag the program's help has, and no other.
#[test]
fn the_reference_has_the_flags_of_the_program() {
    let known = flags(&help());
    assert!(known.len() > 40, "{known:?}");
    let written = flags(&read(&repository().join("documentation/cli.md")));
    let missing: Vec<_> = known.difference(&written).collect();
    assert!(
        missing.is_empty(),
        "not in documentation/cli.md: {missing:?}"
    );
    let invented: Vec<_> = written.difference(&known).collect();
    assert!(invented.is_empty(), "the program has no {invented:?}");
}

/// An `aporia` command in a code block can be typed as it stands: every flag in it exists.
#[test]
fn the_commands_in_the_documentation_use_flags_that_exist() {
    let mut known = flags(&help());
    known.insert("--version".to_string());
    let mut commands = 0;
    for page in pages() {
        let text = read(&page);
        let mut continued = false;
        for line in split_fences(&text).1 {
            let starts = line
                .trim_start()
                .trim_start_matches("$ ")
                .starts_with("aporia ");
            if !(starts || continued) {
                continue;
            }
            continued = line.trim_end().ends_with('\\');
            commands += 1;
            let mut unknown = flags(line.split(" # ").next().unwrap_or_default());
            // What follows `--program` is another program's command line.
            if line.contains("--program") {
                unknown.retain(|flag| line.find(flag.as_str()) <= line.find("--program"));
            }
            unknown.retain(|flag| !known.contains(flag));
            assert!(
                unknown.is_empty(),
                "{}: {unknown:?} in `{line}`",
                page.display()
            );
        }
    }
    assert!(commands > 30, "only {commands} commands were found");
}

/// Every arrow of the crate diagram is a dependency, and every dependency is an arrow or follows from some.
#[test]
fn the_crate_diagram_is_what_the_manifests_say() {
    let page = read(&repository().join("documentation/architecture.md"));
    let section = page.split("## The crates").nth(1).expect("the section");
    let diagram = section.split("```").nth(1).expect("the diagram");
    let mut drawn: BTreeSet<(String, String)> = BTreeSet::new();
    for line in diagram.lines().filter(|line| line.contains("-->")) {
        let steps: Vec<Vec<&str>> = line
            .split("-->")
            .map(|side| side.split('&').map(str::trim).collect())
            .collect();
        for pair in steps.windows(2) {
            for from in &pair[0] {
                for to in &pair[1] {
                    drawn.insert(((*from).to_string(), (*to).to_string()));
                }
            }
        }
    }
    let mut real: BTreeSet<(String, String)> = BTreeSet::new();
    for entry in std::fs::read_dir(repository().join("software/crates"))
        .expect("crates")
        .flatten()
    {
        let name = entry.file_name().to_string_lossy().replace("aporia-", "");
        let manifest = read(&entry.path().join("Cargo.toml"));
        let mut counts = false;
        for line in manifest.lines() {
            if line.starts_with('[') {
                counts = line.ends_with("dependencies]") && !line.contains("dev-");
            } else if counts && let Some(rest) = line.strip_prefix("aporia-") {
                let to = rest.split([' ', '.', '=']).next().unwrap_or_default();
                real.insert((name.clone(), to.to_string()));
            }
        }
    }
    let invented: Vec<_> = drawn.difference(&real).collect();
    assert!(
        invented.is_empty(),
        "drawn and not a dependency: {invented:?}"
    );
    let mut reached = drawn;
    loop {
        let more: Vec<_> = reached
            .iter()
            .flat_map(|(a, b)| {
                let next = reached.iter().filter(move |(from, _)| from == b);
                next.map(move |(_, to)| (a.clone(), to.clone()))
            })
            .filter(|edge| !reached.contains(edge))
            .collect();
        if more.is_empty() {
            break;
        }
        reached.extend(more);
    }
    let missing: Vec<_> = real.difference(&reached).collect();
    assert!(
        missing.is_empty(),
        "a dependency that is not drawn: {missing:?}"
    );
}
