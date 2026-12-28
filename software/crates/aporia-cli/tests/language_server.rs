//! A conversation with `aporia language-server`, as an editor would have it (#277).

use aporia_store::Json;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Editor {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    id: u32,
}

const URI: &str = "file:///nowhere/m.ap";

impl Editor {
    fn new(capabilities: &str) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_aporia"))
            .args(["language-server", "--stdio"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let to = child.stdin.take();
        let from = BufReader::new(child.stdout.take().unwrap());
        let mut out = Self {
            child,
            to,
            from,
            id: 0,
        };
        let early = out.ask("textDocument/hover", "{}");
        assert_eq!(code(&early), Some(-32002.0));
        let hello = out.ask(
            "initialize",
            &format!("{{\"capabilities\":{capabilities}}}"),
        );
        assert!(hello.get("result").unwrap().get("capabilities").is_some());
        out.tell("initialized", "{}");
        out
    }

    fn write(&mut self, body: &str) {
        let to = self.to.as_mut().unwrap();
        write!(to, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        to.flush().unwrap();
    }

    fn tell(&mut self, method: &str, params: &str) {
        self.write(&format!(
            "{{\"jsonrpc\":\"2.0\",\"method\":\"{method}\",\"params\":{params}}}"
        ));
    }

    /// Ask, and read until the answer comes.
    fn ask(&mut self, method: &str, params: &str) -> Json {
        self.id += 1;
        let id = self.id;
        self.write(&format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"{method}\",\"params\":{params}}}"
        ));
        loop {
            let message = self.read();
            if message.get("id").and_then(Json::as_u64) == Some(u64::from(id)) {
                return message;
            }
        }
    }

    fn read(&mut self) -> Json {
        let mut length = 0;
        loop {
            let mut line = String::new();
            assert_ne!(self.from.read_line(&mut line).unwrap(), 0, "it went away");
            if line == "\r\n" {
                break;
            }
            length = line
                .trim()
                .strip_prefix("Content-Length: ")
                .unwrap()
                .parse()
                .unwrap();
        }
        let mut body = vec![0; length];
        self.from.read_exact(&mut body).unwrap();
        Json::parse(&String::from_utf8(body).unwrap()).unwrap()
    }

    fn open(&mut self, text: &str) {
        let text = Json::text(text).to_compact();
        self.tell(
            "textDocument/didOpen",
            &format!("{{\"textDocument\":{{\"uri\":\"{URI}\",\"text\":{text}}}}}"),
        );
    }

    fn change(&mut self, text: &str) {
        let text = Json::text(text).to_compact();
        self.tell(
            "textDocument/didChange",
            &format!(
                "{{\"textDocument\":{{\"uri\":\"{URI}\"}},\"contentChanges\":[{{\"text\":{text}}}]}}"
            ),
        );
    }

    /// The next messages about the text: severity, first line, and what is said.
    fn told(&mut self) -> Vec<(u64, u64, String)> {
        loop {
            let message = self.read();
            if message.get("method").and_then(Json::as_str)
                != Some("textDocument/publishDiagnostics")
            {
                continue;
            }
            let all = message.get("params").unwrap().get("diagnostics").unwrap();
            let one = |d: &Json| {
                let number = |j: Option<&Json>| j.and_then(Json::as_u64).unwrap();
                let start = d.get("range").unwrap().get("start").unwrap();
                (
                    number(d.get("severity")),
                    number(start.get("line")),
                    d.get("message").and_then(Json::as_str).unwrap().to_string(),
                )
            };
            return all.as_array().unwrap().iter().map(one).collect();
        }
    }

    fn at(&mut self, method: &str, line: u32, character: u32) -> Json {
        let params = format!(
            "{{\"textDocument\":{{\"uri\":\"{URI}\"}},\"position\":{{\"line\":{line},\"character\":{character}}}}}"
        );
        self.ask(method, &params).get("result").unwrap().clone()
    }

    fn end(mut self) -> Option<i32> {
        self.to = None;
        self.child.wait().unwrap().code()
    }
}

fn code(answer: &Json) -> Option<f64> {
    answer.get("error")?.get("code")?.as_f64()
}

const MODEL: &str = "model m \"a sentence\" {
  input speed : km/h in [10, 60] \"of the car\"
  let v = speed to m/s
  let root = sqrt(v)
  require v <= 15 m/s
  require v <= 17 m/s
}
";

#[test]
fn an_editor_is_told_what_is_wrong_and_what_is_proven() {
    let mut editor = Editor::new("{}");
    editor.open(MODEL);
    assert_eq!(editor.told(), [], "it compiles");
    let verdicts = editor.told();
    assert_eq!(verdicts.len(), 2, "{verdicts:?}");
    let (severity, line, said) = &verdicts[0];
    assert_eq!((*severity, *line), (1, 4), "{said}");
    assert!(
        said.contains("it is false for example at speed = 5"),
        "{said}"
    );
    assert!(said.contains("For speed in [10, 54]"), "{said}");
    assert_eq!(verdicts[1], (4, 5, "proven for every input".to_string()));

    // A mistake is said at once, and the verdicts on the old text do not come back.
    editor.change(&MODEL.replace("sqrt(v)", "sqrt(w)"));
    let told = editor.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!((told[0].0, told[0].1), (1, 3));
    assert!(told[0].2.contains('w'), "{told:?}");
    editor.change(MODEL);
    assert_eq!(editor.told(), []);
    assert_eq!(editor.told().len(), 2);
    assert!(editor.ask("shutdown", "null").get("result").is_some());
    assert_eq!(
        code(&editor.ask("textDocument/hover", "{}")),
        Some(-32600.0)
    );
    editor.tell("exit", "null");
    assert_eq!(editor.end(), Some(0));
}

#[test]
fn a_word_is_explained_completed_and_found() {
    let mut editor = Editor::new("{\"general\":{\"positionEncodings\":[\"utf-16\",\"utf-8\"]}}");
    editor.open(&MODEL.replace("  let root", "  # \u{1d4ae} \n  let root"));
    let words = |json: &Json| {
        json.get("contents")
            .and_then(|c| c.get("value"))
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string()
    };
    let speed = words(&editor.at("textDocument/hover", 2, 12));
    assert!(speed.contains("input speed : km/h in [10, 60]"), "{speed}");
    assert!(
        speed.contains("In `km/h`.") && speed.contains("of the car"),
        "{speed}"
    );
    let v = words(&editor.at("textDocument/hover", 4, 19));
    assert!(
        v.contains("let v = speed to m/s") && v.contains("In `m/s`."),
        "{v}"
    );
    let root = words(&editor.at("textDocument/hover", 4, 14));
    assert!(root.contains("exists for x >= 0"), "{root}");
    assert_eq!(editor.at("textDocument/hover", 6, 1), Json::Null);

    let there = editor.at("textDocument/definition", 2, 12);
    let start = there.get("range").unwrap().get("start").unwrap();
    assert_eq!(start.get("line").and_then(Json::as_u64), Some(1));
    assert_eq!(start.get("character").and_then(Json::as_u64), Some(8));

    let labels = |json: Json| -> Vec<String> {
        let all = json.as_array().unwrap_or(&[]).to_vec();
        let label = |j: &Json| j.get("label").and_then(Json::as_str).unwrap().to_string();
        all.iter().map(label).collect()
    };
    let begin = labels(editor.at("textDocument/completion", 4, 3));
    assert!(begin.contains(&"require".to_string()), "{begin:?}");
    assert!(!begin.contains(&"sqrt".to_string()), "{begin:?}");
    let inside = labels(editor.at("textDocument/completion", 4, 14));
    for word in ["speed", "v", "sqrt", "pi", "speed_of_light"] {
        assert!(inside.contains(&word.to_string()), "{word}: {inside:?}");
    }
    let units = labels(editor.at("textDocument/completion", 2, 19));
    assert!(units.contains(&"kPa".to_string()), "{units:?}");

    let symbols = editor.ask(
        "textDocument/documentSymbol",
        &format!("{{\"textDocument\":{{\"uri\":\"{URI}\"}}}}"),
    );
    let symbols = symbols.get("result").unwrap().as_array().unwrap();
    assert_eq!(symbols.len(), 4, "{symbols:?}");
    // The editor went away without a word.
    assert_eq!(editor.end(), Some(1));
}

#[test]
fn a_text_is_formatted_and_nonsense_is_survived() {
    let mut editor = Editor::new("{}");
    editor.open("model m{\nlet a=1\n}");
    let params = format!("{{\"textDocument\":{{\"uri\":\"{URI}\"}},\"options\":{{}}}}");
    let edits = editor.ask("textDocument/formatting", &params);
    let edits = edits.get("result").unwrap().as_array().unwrap();
    let new = edits[0].get("newText").and_then(Json::as_str).unwrap();
    assert_eq!(new, "model m {\n  let a = 1\n}\n");
    editor.change(new);
    let edits = editor.ask("textDocument/formatting", &params);
    assert_eq!(edits.get("result").unwrap().as_array(), Some(&[][..]));
    editor.change("model m { let a = \u{221a}2 }");
    assert_eq!(
        code(&editor.ask("textDocument/formatting", &params)),
        Some(-32803.0)
    );

    editor.write("{ this is no JSON");
    assert_eq!(
        code(&loop {
            let message = editor.read();
            if message.get("error").is_some() {
                break message;
            }
        }),
        Some(-32700.0)
    );
    assert_eq!(code(&editor.ask("workspace/none", "[]")), Some(-32601.0));
    for params in [
        "null",
        "[]",
        "{\"textDocument\":7}",
        "{\"textDocument\":{\"uri\":\"x\"},\"position\":{}}",
    ] {
        for method in [
            "hover",
            "definition",
            "completion",
            "documentSymbol",
            "formatting",
        ] {
            let answer = editor.ask(&format!("textDocument/{method}"), params);
            assert_eq!(answer.get("result"), Some(&Json::Null), "{method} {params}");
        }
        editor.tell("textDocument/didOpen", params);
        editor.tell("textDocument/didChange", params);
        editor.tell("textDocument/didClose", params);
        editor.tell("$/cancelRequest", params);
    }
    editor.ask("shutdown", "null");
    editor.tell("exit", "null");
    assert_eq!(editor.end(), Some(0));
}
