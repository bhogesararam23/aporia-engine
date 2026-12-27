//! The comparison with other tools is data, and the pages are made from it. `documentation/data/*.json` is what
//! was read, where and when; the tables of `landscape.md`, `related-research.md`, `frontier.md` and `mathematics.md` have to be what
//! that data gives. To write them again after a change to the data:
//!
//! ```text
//! APORIA_WRITE_TABLES=1 cargo test -p aporia-cli --test landscape
//! ```

use aporia_store::json::Json;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn documentation() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../documentation")
}

fn data(name: &str) -> Json {
    let path = documentation().join("data").join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
    Json::parse(&text).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// A text of `object`. It has to be there and say something.
fn text<'a>(object: &'a Json, key: &str) -> &'a str {
    let found = object.get(key).and_then(Json::as_str).unwrap_or_default();
    assert!(!found.trim().is_empty(), "no `{key}` in {object:?}");
    found
}

fn list<'a>(object: &'a Json, key: &str) -> &'a [Json] {
    object
        .get(key)
        .and_then(Json::as_array)
        .unwrap_or_else(|| panic!("no list `{key}` in {object:?}"))
}

fn entries<'a>(object: &'a Json, key: &str) -> &'a [(String, Json)] {
    match object.get(key) {
        Some(Json::Obj(fields)) => fields,
        _ => panic!("no object `{key}` in {object:?}"),
    }
}

/// A cell must not end its column or its row.
fn cell(value: &str) -> String {
    assert!(!value.contains(['|', '\n']), "`{value}` breaks a table");
    value.to_string()
}

fn table(columns: &[&str], rows: impl Iterator<Item = Vec<String>>) -> String {
    let mut out = format!(
        "| {} |\n|{}\n",
        columns.join(" | "),
        "---|".repeat(columns.len())
    );
    for row in rows {
        assert_eq!(row.len(), columns.len(), "{row:?}");
        let cells: Vec<String> = row.iter().map(|value| cell(value)).collect();
        let _ = writeln!(out, "| {} |", cells.join(" | "));
    }
    out
}

fn linked(tool: &Json) -> String {
    let source = &list(tool, "sources")[0];
    format!("[{}]({})", text(tool, "name"), text(source, "url"))
}

fn release(tool: &Json) -> String {
    match tool.get("release") {
        Some(Json::Null) | None => "not looked up".to_string(),
        Some(Json::Str(said)) => said.clone(),
        Some(it) => format!("{}, {}", text(it, "version"), text(it, "date")),
    }
}

fn taken(tool: &Json) -> String {
    let worth = tool.get("worth_taking").and_then(Json::as_str);
    worth.unwrap_or("").to_string()
}

fn cells(tool: &Json, names: &[&str]) -> Vec<String> {
    let cells = tool.get("cells").expect("cells");
    names
        .iter()
        .map(|name| text(cells, name).to_string())
        .collect()
}

const ISSUES: &str = "https://github.com/bhogesararam23/aporia-engine/issues";

/// The numbers of the issues a feature is planned in, or nothing when it is there or left out.
fn planned(feature: &Json) -> Option<(u64, Vec<u64>)> {
    let plan = feature.get("plan").expect("plan");
    let milestone = plan.get("milestone").and_then(Json::as_u64)?;
    let issues = list(plan, "issues").iter();
    Some((
        milestone,
        issues.map(|i| i.as_u64().expect("a number")).collect(),
    ))
}

fn features() -> String {
    let data = data("features.json");
    let columns = ["what", "who has it", "APORIA today", "next"];
    let rows = list(&data, "features").iter().map(|feature| {
        let next = if let Some((milestone, issues)) = planned(feature) {
            let links: Vec<String> = issues.iter().map(|issue| link(*issue)).collect();
            format!("{milestone}: {}", links.join(", "))
        } else {
            let plan = feature.get("plan").expect("plan");
            match plan.get("here") {
                Some(_) => "it is there".to_string(),
                None => format!("left out: {}", text(plan, "not_planned")),
            }
        };
        let source = text(&list(feature, "sources")[0], "url");
        vec![
            text(feature, "name").to_string(),
            format!("{} ([source]({source}))", text(feature, "others")),
            text(feature, "aporia").to_string(),
            next,
        ]
    });
    table(&columns, rows)
}

fn link(issue: u64) -> String {
    format!("[#{issue}]({ISSUES}/{issue})")
}

/// The milestone and the issue of an idea, or nothing when it is left out or done.
fn place(idea: &Json) -> Option<(u64, u64)> {
    let plan = idea.get("plan").expect("plan");
    let milestone = plan.get("milestone").and_then(Json::as_u64)?;
    let issue = plan.get("issue").and_then(Json::as_u64);
    Some((milestone, issue.expect("an issue")))
}

/// `new` ones were found in no product; `proven` ones were shown to work long ago and are hardly used; `combined`
/// ones put two or three results together that were found apart.
fn ideas(kind: &str) -> String {
    let data = data("ideas.json");
    let chosen: Vec<&Json> = list(&data, "ideas")
        .iter()
        .filter(|idea| text(idea, "kind") == kind)
        .collect();
    assert!(!chosen.is_empty(), "no idea is {kind}");
    table(
        &[
            "idea",
            "on paper",
            "nearest that exists",
            "measured here",
            "next",
        ],
        chosen.into_iter().map(|idea| {
            let next = if let Some((milestone, issue)) = place(idea) {
                format!("{milestone}: {}", link(issue))
            } else {
                let plan = idea.get("plan").expect("plan");
                match plan.get("done").and_then(Json::as_u64) {
                    Some(issue) => format!("done: {}", link(issue)),
                    None => format!("left out: {}", text(plan, "left_out")),
                }
            };
            let sources: Vec<String> = list(idea, "sources")
                .iter()
                .enumerate()
                .map(|(at, source)| format!("[{}]({})", at + 1, text(source, "url")))
                .collect();
            vec![
                text(idea, "name").to_string(),
                format!("{} ({})", text(idea, "on_paper"), sources.join(", ")),
                text(idea, "nearest").to_string(),
                text(idea, "measured").to_string(),
                next,
            ]
        }),
    )
}

/// Each search once, with the ideas it was made for.
fn searches() -> String {
    let data = data("ideas.json");
    let mut rows: Vec<(String, Vec<String>)> = Vec::new();
    for idea in list(&data, "ideas") {
        let name = text(idea, "name").to_string();
        for search in list(idea, "searches") {
            let search = search.as_str().expect("a search is a text");
            match rows.iter_mut().find(|(known, _)| known == search) {
                Some((_, names)) => names.push(name.clone()),
                None => rows.push((search.to_string(), vec![name.clone()])),
            }
        }
    }
    table(
        &["search", "for"],
        rows.into_iter()
            .map(|(search, names)| vec![search, names.join("; ")]),
    )
}

/// The table a marker asks for.
fn made(name: &str) -> String {
    let tools = data("tools.json");
    let of = |group: &'static str| {
        let all: Vec<Json> = list(&tools, "tools")
            .iter()
            .filter(|tool| text(tool, "group") == group)
            .cloned()
            .collect();
        assert!(!all.is_empty(), "no tool in {group}");
        all.into_iter()
    };
    if name == "agent" {
        let asked = ["asks first", "system sandbox", "network of a command"];
        let columns = [&["tool", "licence", "release"][..], &asked].concat();
        return table(
            &columns,
            of("agent").map(|tool| {
                let mut row = vec![linked(&tool), text(&tool, "licence").into(), release(&tool)];
                row.extend(cells(&tool, &asked));
                row
            }),
        );
    }
    if name == "agent-more" {
        let asked = ["going back", "local model"];
        return table(
            &["tool", asked[0], asked[1], "worth taking"],
            of("agent").map(|tool| {
                let mut row = vec![text(&tool, "name").to_string()];
                row.extend(cells(&tool, &asked));
                row.push(taken(&tool));
                row
            }),
        );
    }
    match name {
        "features" => return features(),
        "searches" => return searches(),
        _ => {}
    }
    if let Some(kind) = name.strip_prefix("ideas: ") {
        return ideas(kind);
    }
    if let Some(topic) = name.strip_prefix("papers: ") {
        return papers(topic);
    }
    if name == "datasets" {
        return datasets();
    }
    let group = [
        "record",
        "research",
        "numerics",
        "reliability",
        "testing",
        "mathematics",
    ]
    .into_iter()
    .find(|group| *group == name)
    .unwrap_or_else(|| panic!("no table is called {name}"));
    let asked = ["what it does", "what it does not"];
    let columns = [
        "tool",
        "licence",
        "release",
        asked[0],
        asked[1],
        "worth taking",
    ];
    table(
        &columns,
        of(group).map(|tool| {
            let mut row = vec![linked(&tool), text(&tool, "licence").into(), release(&tool)];
            row.extend(cells(&tool, &asked));
            row.push(taken(&tool));
            row
        }),
    )
}

fn papers(topic: &str) -> String {
    let papers = data("papers.json");
    let chosen: Vec<&Json> = list(&papers, "papers")
        .iter()
        .filter(|paper| text(paper, "topic") == topic)
        .collect();
    assert!(!chosen.is_empty(), "no paper on {topic}");
    table(
        &["paper", "what it found", "what it means here", "read"],
        chosen.into_iter().map(|paper| {
            let others = paper
                .get("authors")
                .and_then(Json::as_u64)
                .expect("authors");
            vec![
                format!(
                    "[{}](https://arxiv.org/abs/{}), {}{}, {}",
                    text(paper, "title"),
                    text(paper, "arxiv"),
                    text(paper, "first_author"),
                    if others > 1 { " and others" } else { "" },
                    text(paper, "published"),
                ),
                text(paper, "found").into(),
                text(paper, "means_for_us").into(),
                text(paper, "read").into(),
            ]
        }),
    )
}

fn datasets() -> String {
    let data = data("datasets.json");
    let keys = ["size", "licence", "what", "use", "state"];
    let columns = [
        "dataset",
        "size",
        "licence",
        "what it is",
        "what for",
        "state",
    ];
    table(
        &columns,
        list(&data, "datasets").iter().map(|set| {
            let mut row = vec![format!("[{}]({})", text(set, "name"), text(set, "url"))];
            row.extend(keys.map(|key| text(set, key).to_string()));
            row
        }),
    )
}

const END: &str = "<!-- end of table -->";

/// The page with every table replaced by the one the data gives, and the names of the tables.
fn with_tables(page: &str) -> (String, BTreeSet<String>) {
    let mut names = BTreeSet::new();
    let mut pieces = page.split("<!-- table: ");
    let mut out = pieces.next().unwrap_or_default().to_string();
    for piece in pieces {
        let (name, rest) = piece.split_once(" -->").expect("a marker ends");
        let (_, after) = rest.split_once(END).expect("a table ends");
        names.insert(name.to_string());
        let _ = write!(
            out,
            "<!-- table: {name} -->

{}
{END}{after}",
            made(name)
        );
    }
    (out, names)
}

#[test]
fn the_tables_are_what_the_data_says() {
    let mut names = BTreeSet::new();
    for page in [
        "landscape.md",
        "related-research.md",
        "frontier.md",
        "mathematics.md",
    ] {
        let path = documentation().join(page);
        let written = std::fs::read_to_string(&path).expect(page);
        let (wanted, found) = with_tables(&written);
        names.extend(found);
        if std::env::var_os("APORIA_WRITE_TABLES").is_some() {
            std::fs::write(&path, wanted).expect(page);
        } else {
            let line = written.lines().zip(wanted.lines()).find(|(a, b)| a != b);
            assert!(
                written == wanted,
                "{page} is not what documentation/data says: {line:?}"
            );
        }
    }
    for (group, _) in entries(&data("tools.json"), "groups") {
        assert!(names.contains(group), "no page has the tools of {group}");
    }
    for (topic, _) in entries(&data("papers.json"), "topics") {
        assert!(
            names.contains(&format!("papers: {topic}")),
            "no page has {topic}"
        );
    }
    assert!(names.contains("datasets"));
    assert!(names.contains("features"));
    assert!(names.contains("ideas: new"));
    assert!(names.contains("ideas: proven"));
    assert!(names.contains("ideas: combined"));
    assert!(names.contains("searches"));
}

/// The comparison and the frontier say where on the roadmap a thing is. The roadmap has to have it there.
#[test]
fn what_is_planned_is_in_its_milestone_on_the_roadmap() {
    let roadmap = std::fs::read_to_string(documentation().join("roadmap.md")).expect("roadmap");
    let (known, new) = (data("features.json"), data("ideas.json"));
    let features = list(&known, "features").iter().filter_map(planned);
    let ideas = list(&new, "ideas").iter().filter_map(place);
    let mut seen = 0;
    for (milestone, issues) in features.chain(ideas.map(|(at, issue)| (at, vec![issue]))) {
        let start = roadmap
            .find(&format!("\n## {milestone}. "))
            // The finished ones are one level down, under the ground that is there.
            .or_else(|| roadmap.find(&format!("\n### {milestone}. ")))
            .unwrap_or_else(|| panic!("the roadmap has no milestone {milestone}"));
        let rest = &roadmap[start + 1..];
        let section = &rest[..rest.find("\n## ").unwrap_or(rest.len())];
        for issue in issues {
            assert!(
                section.contains(&format!("(#{issue})")),
                "#{issue} is not in milestone {milestone} of the roadmap"
            );
            seen += 1;
        }
    }
    assert!(seen > 20, "{seen} things are planned");
}

fn is_a_day(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    parts.iter().map(|part| part.len()).eq([4, 2, 2])
        && parts.concat().chars().all(|c| c.is_ascii_digit())
}

/// What makes the comparison worth anything: each entry says where it was read and when.
#[test]
fn every_entry_names_its_source_and_the_day() {
    let tools = data("tools.json");
    let groups: BTreeSet<&str> = entries(&tools, "groups")
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    let mut ids = BTreeSet::new();
    for tool in list(&tools, "tools") {
        let id = text(tool, "id");
        assert!(ids.insert(id.to_string()), "{id} is there twice");
        assert!(
            groups.contains(text(tool, "group")),
            "{id}: an unknown group"
        );
        text(tool, "licence");
        assert!(!list(tool, "sources").is_empty(), "{id} has no source");
        for source in list(tool, "sources") {
            let url = text(source, "url");
            assert!(url.starts_with("https://") || id == "aporia", "{id}: {url}");
            assert!(is_a_day(text(source, "read")), "{id}: {url}");
            text(source, "says");
        }
        if let Some(release @ Json::Obj(_)) = tool.get("release") {
            assert!(is_a_day(text(release, "date")), "{id}");
            text(release, "registry");
            text(release, "package");
        }
    }
    let features = data("features.json");
    for feature in list(&features, "features") {
        let id = text(feature, "id");
        assert!(
            ids.insert(format!("feature {id}")),
            "feature {id} is there twice"
        );
        for source in list(feature, "sources") {
            assert!(text(source, "url").starts_with("https://"), "{id}");
            assert!(is_a_day(text(source, "read")), "{id}");
            text(source, "says");
        }
    }
    let papers = data("papers.json");
    let ideas = data("ideas.json");
    for idea in list(&ideas, "ideas") {
        let id = text(idea, "id");
        assert!(ids.insert(format!("idea {id}")), "idea {id} is there twice");
        assert!(
            ["new", "proven", "combined"].contains(&text(idea, "kind")),
            "{id}: neither new nor proven nor combined"
        );
        // "Not found" is worth nothing without what was looked for.
        assert!(!list(idea, "searches").is_empty(), "{id}: no search");
        assert!(!list(idea, "sources").is_empty(), "{id}: no source");
        for source in list(idea, "sources") {
            let url = text(source, "url");
            assert!(url.starts_with("https://"), "{id}: {url}");
            assert!(is_a_day(text(source, "read")), "{id}: {url}");
            text(source, "says");
            if let Some(paper) = url.strip_prefix("https://arxiv.org/abs/") {
                let known = list(&papers, "papers").iter();
                assert!(
                    known.clone().any(|entry| text(entry, "arxiv") == paper),
                    "{id}: {paper} is not among the papers"
                );
            }
        }
    }
    for paper in list(&papers, "papers") {
        let id = text(paper, "arxiv");
        assert!(ids.insert(id.to_string()), "{id} is there twice");
        assert!(
            ["abstract", "part of the text"].contains(&text(paper, "read")),
            "{id}"
        );
    }
    let datasets = data("datasets.json");
    for set in list(&datasets, "datasets") {
        let id = text(set, "id");
        assert!(ids.insert(format!("dataset {id}")), "{id} is there twice");
        assert!(text(set, "url").starts_with("https://"), "{id}");
        assert!(
            ["linked", "candidate", "in the repository"].contains(&text(set, "state")),
            "{id}"
        );
    }
    for file in [&tools, &features, &papers, &datasets, &ideas] {
        assert!(is_a_day(text(file, "checked")));
    }
}

/// A table that was changed by hand is noticed, and so is a marker nobody knows.
#[test]
fn a_table_that_was_edited_is_not_the_one_the_data_gives() {
    let page = format!("# A page\n\n<!-- table: datasets -->\n\n| by hand |\n\n{END}\n\nAfter.\n");
    let (wanted, names) = with_tables(&page);
    assert_ne!(page, wanted);
    assert!(
        wanted.starts_with("# A page\n\n<!-- table: datasets -->\n\n| dataset |"),
        "{wanted}"
    );
    assert!(wanted.ends_with(&format!("{END}\n\nAfter.\n")), "{wanted}");
    assert_eq!(names, BTreeSet::from(["datasets".to_string()]));
    assert_eq!(
        with_tables(&wanted).0,
        wanted,
        "writing twice changes nothing"
    );
    assert!(std::panic::catch_unwind(|| made("no such table")).is_err());
}
