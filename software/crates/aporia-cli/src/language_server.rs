//! `aporia language-server`: messages, verdicts, colours of meaning and formatting, in any editor that speaks the
//! Language Server Protocol (version 3.17). An editor starts it and talks to it through standard input and output.
//!
//! It has no state of its own but the open texts. What is said about them comes from `aporia_verdict::editor`.

use crate::run::Exit;
use aporia_store::Json;
use aporia_verdict::editor::{self, Kind, Note};
use aporia_verdict::fmt::formatted;
use aporia_verdict::model::folder;
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Boxes for each rule. Enough for what is proven at all while one waits; `aporia prove` takes ten times as many.
const BOXES: usize = 2_000;

/// Nothing is proven before nobody has typed for so long.
const REST: Duration = Duration::from_millis(300);

/// More than this in one message is a mistake, and not a model.
const LONGEST: usize = 64 << 20;

/// What the loop is told, by the editor and by the threads that prove.
enum Event {
    Message(Json),
    /// It cannot be read, and may still have been a request.
    Unreadable,
    Verdicts {
        uri: String,
        turn: u64,
        notes: Vec<Note>,
    },
    End,
}

struct Document {
    text: String,
    path: PathBuf,
    /// Only a file has neighbours that `use` could mean.
    is_file: bool,
    /// Counts the changes, so that an answer to an old text is thrown away.
    turn: Arc<AtomicU64>,
}

struct Server {
    out: Box<dyn Write>,
    documents: HashMap<String, Document>,
    events: Sender<Event>,
    /// One proof at a time, or a fast typist would start a dozen.
    proving: Arc<Mutex<()>>,
    /// Positions are counted in bytes, and not in units of UTF-16.
    bytes: bool,
    proofs: bool,
    phase: Phase,
}

/// An editor says hello first, and that it wants to stop before it does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    New,
    Open,
    Closing,
}

/// The command. It ends when the editor says so, or goes away.
pub fn command(flags: &[String], _: &mut dyn Write, err: &mut dyn Write) -> Exit {
    // Some editors name the way they talk to a server. There is only this one.
    if let Some(flag) = flags.iter().find(|f| *f != "--stdio") {
        let _ = writeln!(
            err,
            "aporia: {}",
            crate::refuse::unknown_flag(flag, "--stdio")
        );
        return Exit::Usage;
    }
    let (events, heard) = channel();
    let to_loop = events.clone();
    std::thread::spawn(move || listen(&mut std::io::stdin().lock(), &to_loop));
    let server = Server {
        out: Box::new(std::io::stdout()),
        documents: HashMap::new(),
        events,
        proving: Arc::new(Mutex::new(())),
        bytes: false,
        proofs: true,
        phase: Phase::New,
    };
    server.run(&heard)
}

/// Read messages until there are none.
fn listen(from: &mut dyn BufRead, to: &Sender<Event>) {
    loop {
        let event = match message(from) {
            Some(Ok(json)) => Event::Message(json),
            Some(Err(())) => Event::Unreadable,
            None => Event::End,
        };
        let last = matches!(event, Event::End);
        if to.send(event).is_err() || last {
            return;
        }
    }
}

/// One message: a header with its length, an empty line, and that many bytes. `None` at the end.
fn message(from: &mut dyn BufRead) -> Option<Result<Json, ()>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if from.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse::<usize>().ok();
        }
    }
    // Without a length nobody knows where the next message begins.
    let length = length.filter(|n| *n <= LONGEST)?;
    let mut body = vec![0; length];
    from.read_exact(&mut body).ok()?;
    let json = String::from_utf8(body)
        .ok()
        .and_then(|t| Json::parse(&t).ok());
    Some(json.ok_or(()))
}

impl Server {
    fn run(mut self, heard: &Receiver<Event>) -> Exit {
        while let Ok(event) = heard.recv() {
            match event {
                Event::Message(json) => {
                    let method = json.get("method").and_then(Json::as_str).unwrap_or("");
                    if method == "exit" {
                        break;
                    }
                    let nothing = Json::Null;
                    let params = json.get("params").unwrap_or(&nothing);
                    match json.get("id") {
                        Some(id) if !method.is_empty() => {
                            let answer = self.answer(method, params);
                            self.reply(id, answer);
                        }
                        // An answer to a question, and none was asked.
                        Some(_) => {}
                        None => self.note(method, params),
                    }
                }
                Event::Unreadable => {
                    self.reply(&Json::Null, Err((-32700, "this is no JSON".to_string())));
                }
                Event::Verdicts { uri, turn, notes } => {
                    let now = self.documents.get(&uri);
                    if now.is_some_and(|d| d.turn.load(Ordering::SeqCst) == turn) {
                        self.publish(&uri, &notes);
                    }
                }
                Event::End => break,
            }
        }
        if self.phase == Phase::Closing {
            Exit::Clean
        } else {
            Exit::Suspicious
        }
    }

    fn send(&mut self, fields: Vec<(&str, Json)>) {
        let mut all = vec![("jsonrpc", Json::text("2.0"))];
        all.extend(fields);
        let body = Json::object(all).to_compact();
        // An editor that is gone is noticed at the end of standard input.
        let _ = write!(self.out, "Content-Length: {}\r\n\r\n{body}", body.len());
        let _ = self.out.flush();
    }

    fn reply(&mut self, id: &Json, answer: Result<Json, (i32, String)>) {
        let answer = match answer {
            Ok(result) => ("result", result),
            Err((code, message)) => (
                "error",
                Json::object(vec![
                    ("code", Json::Num(f64::from(code))),
                    ("message", Json::text(message)),
                ]),
            ),
        };
        self.send(vec![("id", id.clone()), answer]);
    }

    fn answer(&mut self, method: &str, params: &Json) -> Result<Json, (i32, String)> {
        if self.phase == Phase::New && method != "initialize" {
            return Err((-32002, "not initialized yet".to_string()));
        }
        if self.phase == Phase::Closing {
            return Err((-32600, "shut down already".to_string()));
        }
        Ok(match method {
            "initialize" => self.initialize(params),
            "shutdown" => {
                self.phase = Phase::Closing;
                Json::Null
            }
            "textDocument/hover" => self.hover(params).unwrap_or(Json::Null),
            "textDocument/definition" => self.definition(params).unwrap_or(Json::Null),
            "textDocument/documentSymbol" => self.symbols(params).unwrap_or(Json::Null),
            "textDocument/completion" => self.completion(params).unwrap_or(Json::Null),
            "textDocument/formatting" => return self.formatting(params),
            _ => return Err((-32601, format!("`{method}` is not offered"))),
        })
    }

    fn note(&mut self, method: &str, params: &Json) {
        if self.phase != Phase::Open {
            return;
        }
        let at = |json: &Json, key: &str| json.get(key).cloned().unwrap_or(Json::Null);
        let document = at(params, "textDocument");
        let Some(uri) = document.get("uri").and_then(Json::as_str) else {
            return;
        };
        match method {
            "textDocument/didOpen" => {
                let text = document.get("text").and_then(Json::as_str).unwrap_or("");
                self.changed(uri, text.to_string());
            }
            // The whole text each time, as was agreed on.
            "textDocument/didChange" => {
                let changes = at(params, "contentChanges");
                let last = changes.as_array().and_then(<[Json]>::last);
                if let Some(text) = last.and_then(|c| c.get("text")).and_then(Json::as_str) {
                    self.changed(uri, text.to_string());
                }
            }
            "textDocument/didClose" => {
                if let Some(gone) = self.documents.remove(uri) {
                    gone.turn.fetch_add(1, Ordering::SeqCst);
                }
                self.publish(uri, &[]);
            }
            _ => {}
        }
    }

    fn initialize(&mut self, params: &Json) -> Json {
        self.phase = Phase::Open;
        let get = |path: &[&str]| {
            let mut at = params;
            for key in path {
                at = at.get(key)?;
            }
            Some(at)
        };
        let known = get(&["capabilities", "general", "positionEncodings"]);
        let known = known.and_then(Json::as_array).unwrap_or(&[]);
        self.bytes = known.iter().any(|k| k.as_str() == Some("utf-8"));
        let wish = get(&["initializationOptions", "prove"]).and_then(Json::as_bool);
        self.proofs = wish.unwrap_or(true);
        let encoding = if self.bytes { "utf-8" } else { "utf-16" };
        let yes = || Json::Bool(true);
        Json::object(vec![
            (
                "capabilities",
                Json::object(vec![
                    ("positionEncoding", Json::text(encoding)),
                    ("textDocumentSync", Json::Num(1.0)),
                    ("hoverProvider", yes()),
                    ("definitionProvider", yes()),
                    ("documentSymbolProvider", yes()),
                    ("documentFormattingProvider", yes()),
                    ("completionProvider", Json::object(vec![])),
                ]),
            ),
            (
                "serverInfo",
                Json::object(vec![
                    ("name", Json::text("aporia")),
                    ("version", Json::text(env!("CARGO_PKG_VERSION"))),
                ]),
            ),
        ])
    }

    /// A text is new, or another one. What the compiler says is told at once, and what is proven a little later.
    fn changed(&mut self, uri: &str, text: String) {
        let path = path_of(uri);
        let document = self
            .documents
            .entry(uri.to_string())
            .or_insert_with(|| Document {
                text: String::new(),
                is_file: path.is_some(),
                path: path.unwrap_or_else(|| PathBuf::from("model.ap")),
                turn: Arc::new(AtomicU64::new(0)),
            });
        document.text.clone_from(&text);
        let turn = document.turn.fetch_add(1, Ordering::SeqCst) + 1;
        let counter = document.turn.clone();
        let path = document.path.clone();
        let beside = document.is_file.then(|| folder(&path));
        let notes = editor::messages(&path.display().to_string(), &text, beside);
        let compiles = notes.iter().all(|n| n.kind != Kind::Error);
        self.publish(uri, &notes);
        if !compiles || !self.proofs {
            return;
        }
        let (events, one_at_a_time) = (self.events.clone(), self.proving.clone());
        let uri = uri.to_string();
        std::thread::spawn(move || {
            std::thread::sleep(REST);
            let _turn = one_at_a_time.lock();
            let keep_on = || counter.load(Ordering::SeqCst) == turn;
            if !keep_on() {
                return;
            }
            let work = || editor::verdicts(&path, &text, BOXES, &keep_on);
            // A mistake in the prover is no reason to take the editor's messages away.
            let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
            let mut all = notes;
            all.extend(found.unwrap_or_default());
            let _ = events.send(Event::Verdicts {
                uri,
                turn,
                notes: all,
            });
        });
    }

    fn publish(&mut self, uri: &str, notes: &[Note]) {
        let text = self.documents.get(uri).map_or("", |d| d.text.as_str());
        let all = notes.iter().map(|note| {
            let severity = match note.kind {
                Kind::Error | Kind::Broken => 1.0,
                Kind::Warning => 2.0,
                Kind::Open => 3.0,
                Kind::Proven => 4.0,
            };
            Json::object(vec![
                ("range", range(text, note.from, note.to, self.bytes)),
                ("severity", Json::Num(severity)),
                ("source", Json::text("aporia")),
                ("message", Json::text(&note.text)),
            ])
        });
        let all = all.collect();
        self.send(vec![
            ("method", Json::text("textDocument/publishDiagnostics")),
            (
                "params",
                Json::object(vec![
                    ("uri", Json::text(uri)),
                    ("diagnostics", Json::Arr(all)),
                ]),
            ),
        ]);
    }

    fn document(&self, params: &Json) -> Option<(&str, &Document)> {
        let uri = params.get("textDocument")?.get("uri")?.as_str()?;
        let (uri, document) = self.documents.get_key_value(uri)?;
        Some((uri, document))
    }

    /// The text that a question is about, and the place in it.
    fn place(&self, params: &Json) -> Option<(&str, &Document, usize)> {
        let (uri, document) = self.document(params)?;
        let position = params.get("position")?;
        let line = position.get("line")?.as_u64()?;
        let column = position.get("character")?.as_u64()?;
        let at = offset(&document.text, line, column, self.bytes);
        Some((uri, document, at))
    }

    fn hover(&self, params: &Json) -> Option<Json> {
        let (_, document, at) = self.place(params)?;
        let beside = document.is_file.then(|| folder(&document.path));
        let name = document.path.display().to_string();
        let (from, to, words) = editor::hover(&name, &document.text, beside, at)?;
        let contents = Json::object(vec![
            ("kind", Json::text("markdown")),
            ("value", Json::text(words)),
        ]);
        Some(Json::object(vec![
            ("contents", contents),
            ("range", range(&document.text, from, to, self.bytes)),
        ]))
    }

    fn definition(&self, params: &Json) -> Option<Json> {
        let (uri, document, at) = self.place(params)?;
        let (from, to) = editor::definition(&document.text, at)?;
        Some(Json::object(vec![
            ("uri", Json::text(uri)),
            ("range", range(&document.text, from, to, self.bytes)),
        ]))
    }

    fn symbols(&self, params: &Json) -> Option<Json> {
        let (_, document) = self.document(params)?;
        let text = &document.text;
        let all = editor::names(text).into_iter().map(|n| {
            let kind = match n.what {
                "model" | "use" => 2.0,
                "fn" => 12.0,
                "const" => 14.0,
                _ => 13.0,
            };
            Json::object(vec![
                ("name", Json::text(&n.name)),
                ("detail", Json::text(n.what)),
                ("kind", Json::Num(kind)),
                ("range", range(text, n.line.0, n.line.1, self.bytes)),
                (
                    "selectionRange",
                    range(text, n.place.0, n.place.1, self.bytes),
                ),
            ])
        });
        Some(Json::Arr(all.collect()))
    }

    fn completion(&self, params: &Json) -> Option<Json> {
        let (_, document, at) = self.place(params)?;
        let all = editor::offers(&document.text, at).into_iter().map(|o| {
            let kind = match o.what {
                "name" => 6.0,
                "function" => 3.0,
                "constant" => 21.0,
                "unit" => 11.0,
                "law" => 9.0,
                _ => 14.0,
            };
            Json::object(vec![
                ("label", Json::text(&o.word)),
                ("kind", Json::Num(kind)),
                ("detail", Json::text(&o.form)),
                ("documentation", Json::text(&o.meaning)),
            ])
        });
        Some(Json::Arr(all.collect()))
    }

    fn formatting(&self, params: &Json) -> Result<Json, (i32, String)> {
        let Some((_, document)) = self.document(params) else {
            return Ok(Json::Null);
        };
        let text = &document.text;
        // -32803: the request was fine, and could not be carried out.
        let new = formatted("this file", text).map_err(|e| (-32803, e))?;
        if new == *text {
            return Ok(Json::Arr(Vec::new()));
        }
        Ok(Json::Arr(vec![Json::object(vec![
            ("range", range(text, 0, text.len(), self.bytes)),
            ("newText", Json::text(new)),
        ])]))
    }
}

/// Where the lines of a text begin. A line ends with `\n`, `\r\n` or `\r`.
fn lines(text: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut out = vec![0];
    for (at, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' || (*byte == b'\r' && bytes.get(at + 1) != Some(&b'\n')) {
            out.push(at + 1);
        }
    }
    out
}

/// A place in the text as the protocol counts it: lines, and units of UTF-16 or bytes in the line.
fn offset(text: &str, line: u64, column: u64, bytes: bool) -> usize {
    let lines = lines(text);
    let Some(from) = usize::try_from(line).ok().and_then(|l| lines.get(l)) else {
        return text.len();
    };
    let mut left = column;
    let mut at = *from;
    for ch in text[*from..].chars() {
        let size = if bytes { ch.len_utf8() } else { ch.len_utf16() } as u64;
        if left < size || ch == '\n' || ch == '\r' {
            break;
        }
        left -= size;
        at += ch.len_utf8();
    }
    at
}

fn position(text: &str, at: usize, bytes: bool) -> Json {
    let lines = lines(text);
    let line = lines.partition_point(|from| *from <= at).saturating_sub(1);
    let before = text.get(lines[line]..at).unwrap_or("");
    let column = if bytes {
        before.len()
    } else {
        before.encode_utf16().count()
    };
    Json::object(vec![
        ("line", Json::count(line as u64)),
        ("character", Json::count(column as u64)),
    ])
}

fn range(text: &str, from: usize, to: usize, bytes: bool) -> Json {
    Json::object(vec![
        ("start", position(text, from, bytes)),
        ("end", position(text, to, bytes)),
    ])
}

/// The file of `file:///home/me/a%20model.ap`, and of `file:///c%3A/model.ap` on Windows. `None` for a text that is
/// not saved.
fn path_of(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = &rest[rest.find('/')?..];
    let mut bytes = Vec::with_capacity(rest.len());
    let mut from = rest.bytes();
    while let Some(byte) = from.next() {
        if byte == b'%' {
            let digits = [from.next()?, from.next()?];
            let digits = std::str::from_utf8(&digits).ok()?;
            bytes.push(u8::from_str_radix(digits, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    let path = String::from_utf8(bytes).ok()?;
    let drive = path.as_bytes().get(2) == Some(&b':');
    Some(PathBuf::from(if cfg!(windows) && drive {
        &path[1..]
    } else {
        &path
    }))
}

#[cfg(test)]
mod tests {
    use super::{message, offset, path_of, position};
    use aporia_store::Json;
    use std::io::Cursor;

    #[test]
    fn positions_go_there_and_back() {
        let text = "a\u{10400}b\r\n\u{3b8} = 1\rlast";
        // The example of the specification: b is the third unit of UTF-16.
        assert_eq!(offset(text, 0, 3, false), 5);
        assert_eq!(offset(text, 0, 5, true), 5);
        for bytes in [false, true] {
            for (at, _) in text.char_indices().filter(|(_, c)| *c != '\n') {
                let p = position(text, at, bytes);
                let get = |k: &str| p.get(k).and_then(Json::as_u64).unwrap();
                assert_eq!(offset(text, get("line"), get("character"), bytes), at);
            }
        }
        // Beyond the end of a line is its end, and beyond the text is the end of the text.
        assert_eq!(offset(text, 0, 99, false), 6);
        assert_eq!(offset(text, 9, 0, false), text.len());
    }

    #[test]
    fn a_file_has_a_path_and_a_draft_has_none() {
        let path = path_of("file:///home/me/a%20m%C3%B6del.ap").unwrap();
        assert_eq!(path.to_str(), Some("/home/me/a m\u{f6}del.ap"));
        assert_eq!(path_of("untitled:Untitled-1"), None);
        assert_eq!(path_of("file:///a%zz"), None);
    }

    #[test]
    fn what_is_no_message_ends_or_is_named() {
        let mut from = Cursor::new("Content-Length: 2\r\n\r\n{}content-length: 1\r\nX: y\r\n\r\n{");
        assert!(matches!(message(&mut from), Some(Ok(_))));
        assert!(matches!(message(&mut from), Some(Err(()))));
        assert!(message(&mut from).is_none());
        assert!(message(&mut Cursor::new("X: y\r\n\r\n{}")).is_none());
        assert!(message(&mut Cursor::new("Content-Length: 9\r\n\r\n{}")).is_none());
        assert!(message(&mut Cursor::new("Content-Length: 99999999999\r\n\r\n")).is_none());
    }
}
