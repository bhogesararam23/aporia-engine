//! What a project's own documentation says about the names in a change.
//!
//! In live runs 35 and 38 a model was to put a value right that came out as 1.12, turned a `floor` into a
//! `round`, and broke 4,965 of 15,009 inputs. The README has a section on the very option, and it says "This
//! does not round any numbers." The model never opened it, and when the host showed it what else had changed,
//! it explained that away (#166). A difference does not say which side of it is right; the project's text can.
//!
//! Like `symbols`, this is a scan of lines and advice: it knows headings, paragraphs and fenced code, quotes
//! little, says nothing when there is nothing, and never refuses anything.

use crate::json;
use crate::symbols::{files, is_word, mentions};
use aporia_store::Json;
use std::path::Path;

/// Passages quoted for one change, and the bytes of each.
const MOST_PASSAGES: usize = 3;
const MOST_BYTES: usize = 600;
/// A name that more paragraphs than this mention is a word of the project, and no passage is about it.
const COMMON: usize = 6;
/// Files that say what was, or on what terms, and not what is.
const NOT_ABOUT_NOW: [&str; 14] = [
    "authors",
    "change",
    "code_of_conduct",
    "code-of-conduct",
    "contribut",
    "copying",
    "governance",
    "history",
    "licen",
    "migrat",
    "news",
    "notice",
    "release",
    "security",
];

/// One passage of a project's documentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    /// The name in the change that it is about.
    pub name: String,
    pub path: String,
    /// The line it starts on, from 1.
    pub line: usize,
    pub text: String,
}

impl Passage {
    #[must_use]
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("name", Json::text(&self.name)),
            ("path", Json::text(&self.path)),
            ("line", Json::count(self.line as u64)),
            ("text", Json::text(&self.text)),
        ])
    }

    /// # Errors
    /// A field that is missing or of another kind.
    pub fn from_json(value: &Json) -> Result<Self, String> {
        let fields = json::fields(value).ok_or("a passage is not an object")?;
        json::only(fields, &["name", "path", "line", "text"])?;
        Ok(Self {
            name: json::string(fields, "name")?.to_string(),
            path: json::string(fields, "path")?.to_string(),
            line: usize::try_from(json::u64_value(fields, "line")?)
                .map_err(|error| error.to_string())?,
            text: json::string(fields, "text")?.to_string(),
        })
    }

    /// As the model and the report show it.
    #[must_use]
    pub fn quoted(&self) -> String {
        format!(
            "{}:{}, on `{}`:\n> {}",
            self.path,
            self.line,
            self.name,
            crate::text::spelled(&self.text, |c| c == '\n').replace('\n', "\n> ")
        )
    }
}

fn is_readme(path: &Path) -> bool {
    path.file_stem()
        .is_some_and(|stem| stem.eq_ignore_ascii_case("readme"))
}

/// Whether `path` is documentation of what the project does now.
fn is_documentation(path: &Path) -> bool {
    let name = |part: Option<&std::ffi::OsStr>| {
        part.map_or_else(String::new, |part| {
            part.to_string_lossy().to_ascii_lowercase()
        })
    };
    let stem = name(path.file_stem());
    let known = match name(path.extension()).as_str() {
        "md" | "markdown" | "rst" | "adoc" => true,
        // Any data may be called `.txt`.
        "txt" | "" => stem.starts_with("readme"),
        _ => false,
    };
    known && !NOT_ABOUT_NOW.iter().any(|word| stem.starts_with(word))
}

/// The passages about the names that a change of `path` from `before` to `after` touches, the most telling
/// first. `root` is the workspace.
#[must_use]
pub fn about(root: &Path, path: &str, before: &str, after: &str) -> Vec<Passage> {
    if is_documentation(Path::new(path)) || crate::testfile::is_test_file(path) {
        return Vec::new();
    }
    let names = names(before, after);
    if names.is_empty() {
        return Vec::new();
    }
    let mut documents = files(root, is_documentation);
    // The README is the first a reader would open; then the nearest to the root.
    documents.sort_by_key(|file| (!is_readme(file), file.components().count(), file.clone()));
    let sections: Vec<(String, Vec<Section>)> = documents
        .iter()
        .filter_map(|file| {
            let text = std::fs::read_to_string(file).ok()?;
            let shown = file.strip_prefix(root).unwrap_or(file).to_string_lossy();
            Some((shown.replace('\\', "/"), sections(&text)))
        })
        .collect();
    let mut found: Vec<Passage> = Vec::new();
    for name in &names {
        if found.len() == MOST_PASSAGES {
            break;
        }
        if let Some(passage) = best(&sections, name)
            && !found
                .iter()
                .any(|known| known.path == passage.path && known.line == passage.line)
        {
            found.push(passage);
        }
    }
    found
}

/// The passage that says the most about `name`: the section with it in the heading, or else the first
/// paragraph that mentions it, unless many do.
fn best(documents: &[(String, Vec<Section>)], name: &Name) -> Option<Passage> {
    let passage = |path: &str, line: usize, text: &str| Passage {
        name: name.text.clone(),
        path: path.to_string(),
        line,
        text: shortened(text),
    };
    for (path, sections) in documents {
        // The first heading of a README is the name of the project, whatever function is called the same.
        let title = usize::from(is_readme(Path::new(path))) * 2;
        for section in &sections[title.min(sections.len())..] {
            if name.heads(&section.heading)
                && let Some((line, _)) = section.paragraphs.first()
            {
                let whole: Vec<&str> = section
                    .paragraphs
                    .iter()
                    .map(|(_, text)| text.as_str())
                    .collect();
                return Some(passage(path, *line, &whole.join("\n")));
            }
        }
    }
    let mut paragraphs = documents.iter().flat_map(|(path, sections)| {
        sections
            .iter()
            .flat_map(|section| &section.paragraphs)
            .filter(|(_, text)| name.is_in(text))
            .map(move |(line, text)| (path, *line, text))
    });
    let (path, line, text) = paragraphs.next()?;
    (paragraphs.count() < COMMON).then(|| passage(path, line, text))
}

fn shortened(text: &str) -> String {
    if text.len() <= MOST_BYTES {
        return text.to_string();
    }
    let mut end = MOST_BYTES;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let end = text[..end].rfind(char::is_whitespace).unwrap_or(end);
    format!("{} …", text[..end].trim_end())
}

/// A name in a change.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Name {
    text: String,
    /// It cannot be an ordinary word, as `maxDecimalPoints` and `iso_str` cannot.
    distinct: bool,
}

impl Name {
    fn new(text: &str) -> Self {
        let inner = text.trim_matches('_');
        // A type is mentioned wherever its project is described; what it does has other names.
        let is_type = inner.starts_with(char::is_uppercase) && inner.contains(char::is_lowercase);
        let distinct = inner.len() > 3
            && !is_type
            && !inner.starts_with(|c: char| c.is_ascii_digit())
            && (inner.contains('_')
                || inner.chars().skip(1).any(char::is_uppercase)
                    && inner.chars().any(char::is_lowercase));
        Self {
            text: text.to_string(),
            distinct,
        }
    }

    /// Whether `text` speaks of the name, which has to be written as code.
    fn is_in(&self, text: &str) -> bool {
        let code = |span: &str| {
            if self.distinct {
                return mentions(span, &self.text);
            }
            let called = span.split('(').next().unwrap_or(span).trim();
            called.rsplit(['.', ':', ' ']).next() == Some(self.text.as_str())
        };
        // Every second piece between backticks is code; `` ``name`` `` leaves empty pieces around it.
        text.split('`').skip(1).step_by(2).any(code)
            || text.contains("``") && text.split("``").skip(1).step_by(2).any(code)
    }

    /// Whether a heading is about the name: it has it as code, or is little more than the name.
    fn heads(&self, heading: &str) -> bool {
        self.is_in(heading)
            || self.distinct && mentions(heading, &self.text)
            || heading
                .split(['(', ' '])
                .next()
                .and_then(|word| word.rsplit(['.', ':']).next())
                == Some(self.text.as_str())
                && heading.split_whitespace().count() <= 2
    }
}

/// The names of the lines that the change took away and put in, in their order, and the function around the
/// first of them. Ordinary words of the lines are left out: every text has a `floor` somewhere.
fn names(before: &str, after: &str) -> Vec<Name> {
    let mut found: Vec<Name> = Vec::new();
    let mut add = |name: Name| {
        if !found.contains(&name) {
            found.push(name);
        }
    };
    let diff = crate::diff::unified_file_diff("x", Some(before), Some(after));
    for line in diff
        .lines()
        .skip(2)
        .filter(|line| line.starts_with(['-', '+']))
    {
        for word in line[1..].split(|c| !is_word(c)) {
            let name = Name::new(word);
            if name.distinct {
                add(name);
            }
        }
    }
    if let Some(function) = function_around(before, after) {
        add(Name::new(&function));
    }
    found
}

/// The function that the first changed line is in: the nearest line above that starts one and is indented less.
fn function_around(before: &str, after: &str) -> Option<String> {
    let lines: Vec<&str> = before.lines().collect();
    let first = lines
        .iter()
        .zip(after.lines())
        .take_while(|(old, new)| **old == *new)
        .count()
        .min(lines.len().checked_sub(1)?);
    let indent = |line: &str| line.len() - line.trim_start().len();
    let mut within = indent(lines[first]) + 1;
    lines[..=first].iter().rev().find_map(|line| {
        if line.trim().is_empty() || indent(line) >= within {
            return None;
        }
        within = indent(line);
        let mut words = line.split(|c: char| c.is_whitespace() || c == '(' || c == '<');
        words.find(|word| matches!(*word, "def" | "fn" | "function"))?;
        let name: String = words.next()?.chars().take_while(|c| is_word(*c)).collect();
        (name.len() > 2).then_some(name)
    })
}

/// A heading and the prose under it, up to the next heading. Code and tables are left out: they show, and do
/// not say.
struct Section {
    heading: String,
    /// The line each paragraph starts on, and its text on one line.
    paragraphs: Vec<(usize, String)>,
}

fn sections(text: &str) -> Vec<Section> {
    let mut all = vec![Section {
        heading: String::new(),
        paragraphs: Vec::new(),
    }];
    let lines: Vec<&str> = text.lines().collect();
    let mut fence: Option<&str> = None;
    let mut open = false;
    let mut skip = false;
    for (index, line) in lines.iter().enumerate() {
        let bare = line.trim();
        if let Some(mark) = fence {
            if bare.starts_with(mark) {
                fence = None;
            }
            continue;
        }
        if skip {
            skip = false;
            continue;
        }
        if let Some(mark) = ["```", "~~~"]
            .into_iter()
            .find(|mark| bare.starts_with(mark))
        {
            (fence, open) = (Some(mark), false);
            continue;
        }
        let underlined = lines.get(index + 1).is_some_and(|next| {
            let next = next.trim_end();
            next.len() >= 3
                && next.len() + 2 >= bare.len()
                && ['=', '-', '~', '^']
                    .iter()
                    .any(|mark| next.chars().all(|c| c == *mark))
        });
        let level = bare.len() - bare.trim_start_matches('#').len();
        let heading = if (1..=6).contains(&level) && bare[level..].starts_with(' ') {
            Some(bare.trim_matches('#').trim())
        } else if underlined && !open && !bare.is_empty() && !line.starts_with(' ') {
            skip = true;
            Some(bare)
        } else {
            None
        };
        let current = all.last_mut().expect("never empty");
        if let Some(heading) = heading {
            open = false;
            all.push(Section {
                heading: heading.to_string(),
                paragraphs: Vec::new(),
            });
        } else if bare.is_empty()
            || bare.starts_with('|')
            || bare.starts_with("<!--")
            // Pictures, as the badges at the top.
            || bare.starts_with("![")
            || bare.starts_with("[![")
            // Indented by four: code, unless it goes on with a list.
            || (!open && (line.starts_with("    ") || line.starts_with('\t')))
        {
            open = false;
        } else if open && !bare.starts_with(['-', '*', '+']) {
            let paragraph = &mut current.paragraphs.last_mut().expect("one is open").1;
            paragraph.push(' ');
            paragraph.push_str(&without_addresses(bare));
        } else {
            open = true;
            current
                .paragraphs
                .push((index + 1, without_addresses(bare)));
        }
    }
    all
}

/// A line without the addresses of its links: `[the option](#round)` is `the option`. An address is long, and
/// the names in it are not what the text speaks about.
fn without_addresses(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some((before, address)) = rest.split_once("](") {
        let (Some(open), Some((_, after))) = (before.rfind('['), address.split_once(')')) else {
            break;
        };
        out.push_str(&before[..open]);
        out.push_str(&before[open + 1..]);
        rest = after;
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    const README: &str = "# Durations\n\nShow a duration. Give `units` for others, and `round` to round.\n\n### maxDecimalPoints\n\nThe most decimal\npoints to show.\n\nThis does not round any numbers.\n\n```js\nhumanize(8123, { maxDecimalPoints: 2 });\n```\n\n### round\n\nRounds the smallest unit.\n\nOther\n=====\n\nCall ``update()`` for more. An update is good.\n";

    struct Project(std::path::PathBuf);

    impl Project {
        fn new(tag: &str, documents: &[(&str, &str)]) -> Self {
            let root =
                std::env::temp_dir().join(format!("aporia-passages-{tag}-{}", std::process::id()));
            for (path, text) in documents {
                let path = root.join(path);
                std::fs::create_dir_all(path.parent().expect("a parent")).expect("directory");
                std::fs::write(path, text).expect("file");
            }
            Self(root)
        }

        fn about(&self, before: &str, after: &str) -> Vec<(String, usize, String)> {
            about(&self.0, "src/x.js", before, after)
                .into_iter()
                .map(|found| (found.path, found.line, found.text))
                .collect()
        }
    }

    impl Drop for Project {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_section_on_an_option_is_quoted_when_the_code_for_it_changes() {
        let project = Project::new(
            "option",
            &[
                ("HISTORY.md", "maxDecimalPoints was added.\n"),
                ("README.md", README),
            ],
        );
        let code = |f: &str| {
            format!("function render(options) {{\n  return Math.{f}(n * maxDecimalPoints);\n}}\n")
        };
        assert_eq!(
            project.about(&code("floor"), &code("round")),
            [(
                "README.md".to_string(),
                7,
                "The most decimal points to show.\nThis does not round any numbers.".to_string()
            )]
        );
    }

    #[test]
    fn an_ordinary_word_counts_only_as_the_function_and_where_it_is_written_as_code() {
        let project = Project::new("word", &[("README.md", README)]);
        let code = |f: &str| format!("def update(self, x):\n    if x:\n        return {f}(x)\n");
        let found = project.about(&code("floor"), &code("round"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].1, 23);
        // The title of a README is the project's name; the title of another page is what the page is about.
        let page = "# update\n\nHow to.\n";
        for (path, wanted) in [("README.md", 0), ("docs/update.md", 1)] {
            let project = Project::new("title", &[(path, page)]);
            assert_eq!(
                project.about(&code("floor"), &code("round")).len(),
                wanted,
                "{path}"
            );
        }
        assert!(!Name::new("update").is_in("An update is good."));
        assert!(Name::new("update").is_in("Use `x.update(y)`."));
    }

    #[test]
    fn nothing_is_quoted_when_nothing_is_said_or_a_word_is_everywhere() {
        let many = "`total_sum` is one.\n\n".repeat(COMMON + 2);
        let project = Project::new("quiet", &[("docs/a.md", &many), ("notes.txt", "some_name")]);
        assert_eq!(project.about("a = total_sum\n", "b = total_sum\n"), []);
        assert_eq!(project.about("a = some_name\n", "b = some_name\n"), []);
        // Changing the documentation, or a test, is not a change of what it speaks about.
        for path in ["docs/a.md", "tests/test_a.py"] {
            assert_eq!(about(&project.0, path, "total_sum", "x"), []);
        }
    }

    #[test]
    fn names_are_what_the_code_does_and_not_types_numbers_or_addresses() {
        for word in ["ByteSize", "5KiB", "Math", "floor", "_x"] {
            assert!(!Name::new(word).distinct, "{word}");
        }
        for word in ["maxDecimalPoints", "iso_str", "MAX_SIZE", "_private_name"] {
            assert!(Name::new(word).distinct, "{word}");
        }
        assert_eq!(
            without_addresses("See [the `round` option](#round), x[1] and [a](b/some_name)."),
            "See the `round` option, x[1] and a."
        );
        let text = "[![b](https://x/some_name)](y)\n\nIt uses [this](https://x/some_name).\n";
        let project = Project::new("noise", &[("README.md", text)]);
        assert_eq!(project.about("a = some_name\n", "b = some_name\n"), []);
    }

    #[test]
    fn a_passage_is_short_and_ends_at_a_word() {
        let long = format!("# Items\n\n### maxItems\n\n{}\n", "élan vital ".repeat(200));
        let project = Project::new("long", &[("README.md", &long)]);
        let found = project.about("maxItems = 1\n", "maxItems = 2\n");
        assert!(found[0].2.len() <= MOST_BYTES + 5 && found[0].2.ends_with(" …"));
    }

    #[test]
    fn the_function_around_a_change_is_the_nearest_above_with_less_indent() {
        let text = "fn outer() {\n    fn inner(x: u8) {\n        a\n    }\n    b\n}\n";
        let changed = |from: &str| function_around(text, &text.replacen(from, "z", 1));
        assert_eq!(changed("        a").as_deref(), Some("inner"));
        assert_eq!(changed("    b").as_deref(), Some("outer"));
        assert_eq!(function_around("", "a"), None);
    }
}
