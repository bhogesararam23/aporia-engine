//! The OpenAI-compatible wire shape, shared by the plain-HTTP and HTTPS providers.
//!
//! One request and one response, read as it is written when the server streams it (`stream.rs`).
//! The encoding and decoding live here so the two transports cannot drift apart; only the way a byte
//! stream is obtained differs between them.

use super::stream::{CUT_BY_SERVER, Pieces, read_reply};
use super::{ModelRequest, ModelResponse, ProviderError, Role, ToolCall};
use crate::json;
use aporia_store::Json;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const MAX_HEADER_BYTES: usize = 64 * 1024;
pub const MAX_BODY_BYTES: u64 = 4 * 1024 * 1024;
pub const ERROR_BODY_BYTES: usize = 4096;
pub(super) const NOTHING_SAID: &str = "the model returned neither text nor a tool call";

/// The endpoint a base URL names: scheme, host, port and the chat-completions path.
#[derive(Debug)]
pub struct Endpoint {
    pub https: bool,
    pub host: String,
    pub port: u16,
    pub path: String,
}

/// Parse `http(s)://host[:port][/v1]`; `/chat/completions` is appended unless already present.
pub fn parse_base(base: &str) -> Result<Endpoint, ProviderError> {
    let (https, rest) = if let Some(rest) = base.strip_prefix("https://") {
        (true, rest)
    } else if let Some(rest) = base.strip_prefix("http://") {
        (false, rest)
    } else {
        return Err(ProviderError::Malformed(
            "the endpoint must start with http:// or https://".to_string(),
        ));
    };
    let (authority, mut path) = match rest.find('/') {
        Some(at) => (&rest[..at], rest[at..].to_string()),
        None => (rest, String::new()),
    };
    if authority.is_empty() {
        return Err(ProviderError::Malformed(
            "the endpoint has no host".to_string(),
        ));
    }
    if authority.contains('@') {
        return Err(ProviderError::Malformed(
            "userinfo in the endpoint is not supported".to_string(),
        ));
    }
    let (host, port) = split_authority(authority, if https { 443 } else { 80 })?;
    if path.contains('?') || path.contains('#') {
        return Err(ProviderError::Malformed(
            "a query or fragment in the endpoint is not supported".to_string(),
        ));
    }
    while path.ends_with('/') {
        path.pop();
    }
    if !path.ends_with("/chat/completions") {
        path.push_str("/chat/completions");
    }
    if !path.starts_with('/') {
        path.insert(0, '/');
    }
    Ok(Endpoint {
        https,
        host,
        port,
        path,
    })
}

fn split_authority(authority: &str, default_port: u16) -> Result<(String, u16), ProviderError> {
    if let Some(rest) = authority.strip_prefix('[') {
        let end = rest.find(']').ok_or_else(|| {
            ProviderError::Malformed("an IPv6 host must close its bracket".to_string())
        })?;
        let host = &rest[..end];
        let after = &rest[end + 1..];
        let port = match after.strip_prefix(':') {
            Some(port) => parse_port(port)?,
            None if after.is_empty() => default_port,
            None => {
                return Err(ProviderError::Malformed(
                    "unexpected text after an IPv6 host".to_string(),
                ));
            }
        };
        return Ok((host.to_string(), port));
    }
    match authority.rsplit_once(':') {
        Some((host, port)) if !host.contains(':') => Ok((host.to_string(), parse_port(port)?)),
        Some(_) => Err(ProviderError::Malformed(
            "an IPv6 host must be written in brackets".to_string(),
        )),
        None => Ok((authority.to_string(), default_port)),
    }
}

fn parse_port(text: &str) -> Result<u16, ProviderError> {
    text.parse::<u16>()
        .map_err(|_| ProviderError::Malformed(format!("`{text}` is not a port")))
}

/// A socket whose every read and write is bounded by one deadline for the whole request.
///
/// `set_read_timeout` bounds a *single* read, so a server that sends one byte every few seconds can
/// keep a request alive indefinitely while never exceeding it. Here each operation first re-arms the
/// socket with the time that is left, and fails with `TimedOut` once there is none, so the total is
/// bounded however the bytes arrive. It wraps the TCP stream, underneath TLS, so the handshake is
/// bounded by the same deadline.
#[derive(Debug)]
pub struct Deadlined {
    stream: TcpStream,
    deadline: Instant,
}

impl Deadlined {
    fn remaining(&self) -> std::io::Result<Duration> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "the request deadline passed",
            ));
        }
        Ok(left)
    }
}

impl Read for Deadlined {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.stream.set_read_timeout(Some(self.remaining()?))?;
        self.stream.read(buffer)
    }
}

impl Write for Deadlined {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.stream.set_write_timeout(Some(self.remaining()?))?;
        self.stream.write(buffer)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

/// Resolve `host:port` without waiting longer than the deadline.
///
/// `ToSocketAddrs` has no timeout of its own and a resolver that is unreachable can block for a long
/// time, so a name is resolved on a helper thread and abandoned (not interrupted: std cannot) when
/// the deadline passes. An address literal needs no resolver and is not looked up.
fn resolve(host: &str, port: u16, deadline: Instant) -> Result<Vec<SocketAddr>, ProviderError> {
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = bare.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(ProviderError::Timeout);
    }
    let (send, receive) = mpsc::channel();
    let name = format!("{host}:{port}");
    let lookup = name.clone();
    std::thread::spawn(move || {
        let _ = send.send(
            lookup
                .to_socket_addrs()
                .map(Iterator::collect::<Vec<SocketAddr>>),
        );
    });
    match receive.recv_timeout(left) {
        Ok(Ok(addresses)) => Ok(addresses),
        Ok(Err(error)) => Err(ProviderError::Unreachable(format!("{name}: {error}"))),
        Err(_) => Err(ProviderError::Timeout),
    }
}

/// Open a TCP connection to `host:port`, resolving and connecting within `deadline` in total (not
/// per address), and return it with every later read and write bounded by the same deadline.
pub fn connect(host: &str, port: u16, deadline: Instant) -> Result<Deadlined, ProviderError> {
    let addresses = resolve(host, port, deadline)?;
    let mut last = None;
    for address in addresses {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ProviderError::Timeout);
        }
        match TcpStream::connect_timeout(&address, left) {
            Ok(stream) => return Ok(Deadlined { stream, deadline }),
            Err(error) => last = Some(error),
        }
    }
    Err(ProviderError::Unreachable(format!(
        "could not connect to {host}:{port}: {}",
        last.map_or_else(|| "no address".to_string(), |error| error.to_string())
    )))
}

/// Whether an error is about streaming. Gateways speak of an "upstream" that failed, which is not.
fn refuses_to_stream(body: &str) -> bool {
    body.to_ascii_lowercase()
        .replace("upstream", "")
        .contains("stream")
}

/// Ask for a reply: streamed, unless this server is known to refuse that (`streams`). `send` makes one
/// request with the body it is given.
///
/// # Errors
/// What `send` answers, unless asking once more without streaming helps.
pub fn ask(
    model: &str,
    request: &ModelRequest,
    streams: &mut bool,
    mut send: impl FnMut(&str) -> Result<ModelResponse, ProviderError>,
) -> Result<ModelResponse, ProviderError> {
    let answer = send(&encode_request(model, request, *streams).to_compact());
    if !*streams {
        return answer;
    }
    match &answer {
        // Older llama.cpp servers do not stream tool calls, and some hosted models want an account to be
        // verified first. Both say so, and answer in one piece.
        Err(ProviderError::Status(400 | 403 | 422 | 500 | 501, body))
            if refuses_to_stream(body) =>
        {
            *streams = false;
        }
        Err(ProviderError::Stream(_)) => {}
        _ => return answer,
    }
    send(&encode_request(model, request, false).to_compact())
}

/// One chat request over an already-connected stream, and the reply, streamed or not as the server likes.
/// `extra_headers` carry the authorization the HTTPS provider adds; their values never appear in an error
/// message. `watch` hears how many bytes the model has written.
///
/// # Errors
/// An error status, a broken connection, or an answer that is no reply.
pub fn chat(
    stream: &mut (impl Read + Write),
    (host, port): (&str, u16),
    path: &str,
    body: &str,
    extra_headers: &[(String, String)],
    watch: &mut dyn FnMut(u64),
) -> Result<ModelResponse, ProviderError> {
    let mut headers = vec![
        ("Content-Type".to_string(), "application/json".to_string()),
        ("Content-Length".to_string(), body.len().to_string()),
    ];
    headers.extend_from_slice(extra_headers);
    let (head, buffered) = send(stream, "POST", (host, port), path, body, &headers)?;
    if head.events && head.is_success() {
        return read_reply(&mut Pieces::new(stream, buffered, head.framing), watch).map_err(
            |error| match error {
                ProviderError::Malformed(reason) => ProviderError::Stream(reason),
                other => other,
            },
        );
    }
    let text = whole_body(stream, &head, buffered)?;
    let document = Json::parse(&text)
        .map_err(|error| ProviderError::Malformed(format!("the answer is not JSON: {error}")))?;
    decode_response(&document)
}

/// The names in the server's model list (`GET .../models`), over an already-connected stream. `path` is
/// the chat-completions path of the endpoint.
pub fn list_models(
    stream: &mut (impl Read + Write),
    host: &str,
    port: u16,
    path: &str,
    extra_headers: &[(String, String)],
) -> Result<Vec<String>, ProviderError> {
    let base = path.strip_suffix("/chat/completions").unwrap_or(path);
    let (head, buffered) = send(
        stream,
        "GET",
        (host, port),
        &format!("{base}/models"),
        "",
        extra_headers,
    )?;
    let text = whole_body(stream, &head, buffered)?;
    let document = Json::parse(&text).map_err(|error| {
        ProviderError::Malformed(format!("the model list is not JSON: {error}"))
    })?;
    let models = crate::json::fields(&document)
        .and_then(|fields| crate::json::field(fields, "data"))
        .and_then(Json::as_array)
        .ok_or_else(|| ProviderError::Malformed("the model list has no `data`".to_string()))?;
    Ok(models
        .iter()
        .filter_map(crate::json::fields)
        .filter_map(|model| crate::json::field(model, "id"))
        .filter_map(Json::as_str)
        .map(str::to_string)
        .collect())
}

/// What the headers of a response say.
struct Head {
    status: u16,
    framing: Framing,
    /// The body is a stream of events.
    events: bool,
}

impl Head {
    fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Send one request and read the headers of its response, with what came after them.
fn send(
    stream: &mut (impl Read + Write),
    method: &str,
    (host, port): (&str, u16),
    path: &str,
    body: &str,
    headers: &[(String, String)],
) -> Result<(Head, Vec<u8>), ProviderError> {
    let host_header = if host.contains(':') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host_header}\r\nAccept: application/json, text/event-stream\r\nConnection: close\r\n"
    );
    for (name, value) in headers {
        let _ = write!(request, "{name}: {value}\r\n");
    }
    request.push_str("\r\n");
    request.push_str(body);
    stream
        .write_all(request.as_bytes())
        .map_err(map_io("sending the request"))?;

    let mut received = Vec::new();
    let mut chunk = [0u8; 4096];
    let header_end = loop {
        if let Some(at) = find(&received, b"\r\n\r\n") {
            break at + 4;
        }
        if received.len() > MAX_HEADER_BYTES {
            return Err(ProviderError::Limit(format!(
                "response headers exceed {MAX_HEADER_BYTES} bytes"
            )));
        }
        let read = stream
            .read(&mut chunk)
            .map_err(map_io("reading the response"))?;
        if read == 0 {
            return Err(ProviderError::Malformed(
                "the endpoint closed before the response headers were complete".to_string(),
            ));
        }
        received.extend_from_slice(&chunk[..read]);
    };

    let header_text = String::from_utf8_lossy(&received[..header_end - 4]).to_string();
    let head = parse_headers(&header_text)?;
    Ok((head, received.split_off(header_end)))
}

/// The whole body of a response, or the error that its status is.
fn whole_body(
    stream: &mut impl Read,
    head: &Head,
    buffered: Vec<u8>,
) -> Result<String, ProviderError> {
    let success = head.is_success();
    // A success body is bounded by MAX_BODY_BYTES and an overrun is an error. An error body is only
    // ever shown as an excerpt, so it is read leniently up to that excerpt: the status code is the
    // information, and a malformed or oversized error page must not replace it.
    let cap = if success {
        MAX_BODY_BYTES as usize
    } else {
        ERROR_BODY_BYTES
    };
    let body_bytes = read_body(stream, buffered, head.framing, cap, !success)?;
    let text = String::from_utf8_lossy(&body_bytes).to_string();
    if !success {
        return Err(ProviderError::Status(head.status, excerpt(text)));
    }
    Ok(text)
}

/// How the end of a response body is signalled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Framing {
    Length(u64),
    Chunked,
    /// Neither: the body runs until the server closes the connection (`Connection: close`).
    UntilClose,
}

/// Read more bytes into `raw`; zero means the peer closed.
pub(super) fn fill(
    stream: &mut impl Read,
    raw: &mut Vec<u8>,
    what: &'static str,
) -> Result<usize, ProviderError> {
    let mut chunk = [0u8; 4096];
    let read = stream.read(&mut chunk).map_err(map_io(what))?;
    raw.extend_from_slice(&chunk[..read]);
    Ok(read)
}

fn closed_early(lenient: bool, body: Vec<u8>, detail: String) -> Result<Vec<u8>, ProviderError> {
    if lenient {
        Ok(body)
    } else {
        Err(ProviderError::Malformed(detail))
    }
}

/// Read the body that follows the headers. `buffered` holds whatever arrived with them.
///
/// With `lenient` (an error response) the body is cut at `cap` bytes and a short or malformed body
/// yields what was read; otherwise `cap` is a hard limit and anything unexpected is an error.
fn read_body(
    stream: &mut impl Read,
    buffered: Vec<u8>,
    framing: Framing,
    cap: usize,
    lenient: bool,
) -> Result<Vec<u8>, ProviderError> {
    match framing {
        Framing::Length(declared) => {
            let declared = usize::try_from(declared).map_err(|_| {
                ProviderError::Limit(
                    "the declared response length does not fit this machine".to_string(),
                )
            })?;
            if !lenient && declared > cap {
                return Err(ProviderError::Limit(format!(
                    "the response body exceeds {cap} bytes"
                )));
            }
            let target = declared.min(cap);
            let mut body = buffered;
            while body.len() < target {
                if fill(stream, &mut body, "reading the response body")? == 0 {
                    let detail = format!(
                        "the endpoint closed with {} of {declared} body bytes",
                        body.len()
                    );
                    return closed_early(lenient, body, detail);
                }
            }
            body.truncate(target);
            Ok(body)
        }
        Framing::UntilClose => {
            let mut body = buffered;
            while body.len() <= cap {
                if fill(stream, &mut body, "reading the response body")? == 0 {
                    break;
                }
            }
            if body.len() > cap {
                if !lenient {
                    return Err(ProviderError::Limit(format!(
                        "the response body exceeds {cap} bytes"
                    )));
                }
                body.truncate(cap);
            }
            Ok(body)
        }
        Framing::Chunked => read_chunked(stream, buffered, cap, lenient),
    }
}

/// Decode a `Transfer-Encoding: chunked` body (RFC 9112 section 7.1). Trailers are ignored.
fn read_chunked(
    stream: &mut impl Read,
    mut raw: Vec<u8>,
    cap: usize,
    lenient: bool,
) -> Result<Vec<u8>, ProviderError> {
    const MAX_SIZE_LINE: usize = 1024;
    let mut out: Vec<u8> = Vec::new();
    let mut pos = 0usize;
    loop {
        let line_end = loop {
            if let Some(at) = find(&raw[pos..], b"\r\n") {
                break pos + at;
            }
            if raw.len() - pos > MAX_SIZE_LINE {
                return closed_early(lenient, out, "a chunk size line is too long".to_string());
            }
            if fill(stream, &mut raw, "reading the response body")? == 0 {
                return closed_early(
                    lenient,
                    out,
                    "the endpoint closed in the middle of a chunked body".to_string(),
                );
            }
        };
        let line = String::from_utf8_lossy(&raw[pos..line_end]).to_string();
        let size_text = line.split(';').next().unwrap_or("").trim();
        let Ok(size) = usize::from_str_radix(size_text, 16) else {
            return closed_early(lenient, out, format!("`{size_text}` is not a chunk size"));
        };
        pos = line_end + 2;
        if size == 0 {
            return Ok(out);
        }
        if !lenient && out.len().saturating_add(size) > cap {
            return Err(ProviderError::Limit(format!(
                "the response body exceeds {cap} bytes"
            )));
        }
        let want = if lenient {
            size.min(cap - out.len())
        } else {
            size
        };
        while raw.len() < pos + want {
            if fill(stream, &mut raw, "reading the response body")? == 0 {
                let available = (raw.len() - pos).min(want);
                out.extend_from_slice(&raw[pos..pos + available]);
                return closed_early(
                    lenient,
                    out,
                    "the endpoint closed in the middle of a chunk".to_string(),
                );
            }
        }
        out.extend_from_slice(&raw[pos..pos + want]);
        if lenient && out.len() >= cap {
            return Ok(out);
        }
        pos += size;
        while raw.len() < pos + 2 {
            if fill(stream, &mut raw, "reading the response body")? == 0 {
                return closed_early(
                    lenient,
                    out,
                    "the endpoint closed in the middle of a chunk".to_string(),
                );
            }
        }
        if &raw[pos..pos + 2] != b"\r\n" {
            return closed_early(lenient, out, "a chunk is not followed by CRLF".to_string());
        }
        pos += 2;
        // Keep the buffer from growing with the whole body.
        raw.drain(..pos);
        pos = 0;
    }
}

/// The first [`ERROR_BODY_BYTES`] of an error body, cut on a character boundary.
///
/// `String::truncate` panics when the length falls inside a multibyte character, and the body here
/// has been through `from_utf8_lossy`, so any non-ASCII page can put one exactly at the cut.
pub(super) fn excerpt(mut text: String) -> String {
    if text.len() > ERROR_BODY_BYTES {
        let mut end = ERROR_BODY_BYTES;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    text
}

/// Map an I/O failure onto the provider error that describes it.
pub fn map_io(what: &'static str) -> impl FnOnce(std::io::Error) -> ProviderError {
    move |error| {
        if error.kind() == std::io::ErrorKind::TimedOut
            || error.kind() == std::io::ErrorKind::WouldBlock
        {
            ProviderError::Timeout
        } else {
            ProviderError::Unreachable(format!("{what}: {error}"))
        }
    }
}

fn parse_headers(header_text: &str) -> Result<Head, ProviderError> {
    let mut lines = header_text.split("\r\n");
    let status_line = lines
        .next()
        .ok_or_else(|| ProviderError::Malformed("the response has no status line".to_string()))?;
    let mut parts = status_line.splitn(3, ' ');
    let version = parts.next().unwrap_or("");
    if !version.starts_with("HTTP/") {
        return Err(ProviderError::Malformed(
            "the response does not start with an HTTP status line".to_string(),
        ));
    }
    let status = parts
        .next()
        .and_then(|text| text.parse::<u16>().ok())
        .ok_or_else(|| ProviderError::Malformed("the status code is not a number".to_string()))?;
    let mut length: Option<u64> = None;
    let mut chunked = false;
    let mut events = false;
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (name, value) = line.split_once(':').ok_or_else(|| {
            ProviderError::Malformed(format!("malformed response header `{line}`"))
        })?;
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim();
        match name.as_str() {
            "content-length" => {
                let parsed = value.parse::<u64>().map_err(|_| {
                    ProviderError::Malformed("content-length is not a number".to_string())
                })?;
                // Two different lengths is the request-smuggling shape; refuse rather than pick one.
                if length.is_some_and(|earlier| earlier != parsed) {
                    return Err(ProviderError::Malformed(
                        "the response carries conflicting content-length headers".to_string(),
                    ));
                }
                length = Some(parsed);
            }
            "content-type" => events = value.to_ascii_lowercase().starts_with("text/event-stream"),
            "transfer-encoding" if value.to_ascii_lowercase().contains("chunked") => chunked = true,
            _ => {}
        }
    }
    // Chunked framing wins over a length, as the standard says.
    let framing = if chunked {
        Framing::Chunked
    } else if let Some(length) = length {
        Framing::Length(length)
    } else {
        Framing::UntilClose
    };
    Ok(Head {
        status,
        framing,
        events,
    })
}

pub(super) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[must_use]
pub fn encode_request(model: &str, request: &ModelRequest, stream: bool) -> Json {
    Json::object(vec![
        ("model", Json::text(model)),
        (
            "messages",
            Json::Arr(request.messages.iter().map(encode_message).collect()),
        ),
        (
            "tools",
            Json::Arr(request.tools.iter().map(encode_tool).collect()),
        ),
        ("tool_choice", Json::text("auto")),
        ("temperature", Json::Num(0.0)),
        ("stream", Json::Bool(stream)),
    ])
}

fn encode_message(message: &super::Message) -> Json {
    let mut fields = vec![("role", Json::text(message.role.as_str()))];
    match message.role {
        Role::Tool => {
            fields.push((
                "tool_call_id",
                Json::text(message.tool_call_id.clone().unwrap_or_default()),
            ));
            fields.push(("content", Json::text(message.content.clone())));
        }
        Role::Assistant if !message.tool_calls.is_empty() => {
            // Always a string. `null` is what the OpenAI specification allows for a message that
            // only calls tools, but strict OpenAI-compatible servers (llama-cpp-python among them)
            // validate `content` as a string and refuse the request with a 422 (#128), which stops a
            // tool-using conversation at its second turn. An empty string says the same and is
            // accepted everywhere.
            fields.push(("content", Json::text(message.content.clone())));
            fields.push((
                "tool_calls",
                Json::Arr(message.tool_calls.iter().map(encode_call).collect()),
            ));
        }
        _ => fields.push(("content", Json::text(message.content.clone()))),
    }
    Json::object(fields)
}

/// The arguments of an earlier call as a server will take them back. A reply that was cut off leaves text that is
/// not JSON, and llama.cpp's server answers every later request that holds it with a 500, so that one reply ended
/// a session for good (live run 29). The record keeps what the model sent; the server is given an object that
/// says so.
fn sendable_arguments(arguments: &str) -> Json {
    if let Ok(Json::Obj(_)) = Json::parse(arguments) {
        return Json::text(arguments);
    }
    let start: String = arguments.chars().take(200).collect();
    Json::text(Json::object(vec![("not_valid_json", Json::text(start))]).to_compact())
}

fn encode_call(call: &ToolCall) -> Json {
    Json::object(vec![
        ("id", Json::text(call.id.clone())),
        ("type", Json::text("function")),
        (
            "function",
            Json::object(vec![
                ("name", Json::text(call.name.clone())),
                ("arguments", sendable_arguments(&call.arguments)),
            ]),
        ),
    ])
}

fn encode_tool(tool: &super::ToolSchema) -> Json {
    Json::object(vec![
        ("type", Json::text("function")),
        (
            "function",
            Json::object(vec![
                ("name", Json::text(tool.name.clone())),
                ("description", Json::text(tool.description.clone())),
                ("parameters", tool.parameters.clone()),
            ]),
        ),
    ])
}

pub fn decode_response(document: &Json) -> Result<ModelResponse, ProviderError> {
    let fields = json::fields(document)
        .ok_or_else(|| ProviderError::Malformed("the answer is not a JSON object".to_string()))?;
    let choices = json::array(fields, "choices").map_err(ProviderError::Malformed)?;
    let first = choices
        .first()
        .ok_or_else(|| ProviderError::Malformed("the answer has no choices".to_string()))?;
    let first = json::fields(first)
        .ok_or_else(|| ProviderError::Malformed("the first choice is not an object".to_string()))?;
    let cut = json::field(first, "finish_reason")
        .and_then(Json::as_str)
        .filter(|reason| *reason == "length")
        .map(|_| CUT_BY_SERVER.to_string());
    let message = json::field(first, "message")
        .and_then(json::fields)
        .ok_or_else(|| {
            ProviderError::Malformed("the first choice has no message object".to_string())
        })?;
    let content = match json::field(message, "content") {
        None | Some(Json::Null) => None,
        Some(Json::Str(text)) => Some(text.clone()),
        Some(_) => {
            return Err(ProviderError::Malformed(
                "message content is not a string; content parts are not supported".to_string(),
            ));
        }
    };
    let tool_calls = match json::field(message, "tool_calls") {
        None | Some(Json::Null) => Vec::new(),
        Some(value) => {
            let calls = value.as_array().ok_or_else(|| {
                ProviderError::Malformed("message tool_calls is not an array".to_string())
            })?;
            calls
                .iter()
                .enumerate()
                .map(|(index, call)| {
                    decode_call(call).map_err(|reason| {
                        ProviderError::Malformed(format!("tool_calls[{index}]: {reason}"))
                    })
                })
                .collect::<Result<Vec<_>, _>>()?
        }
    };
    if content.as_deref().is_none_or(str::is_empty) && tool_calls.is_empty() && cut.is_none() {
        return Err(ProviderError::Malformed(NOTHING_SAID.to_string()));
    }
    Ok(ModelResponse {
        content,
        tool_calls,
        cut,
    })
}

fn decode_call(value: &Json) -> Result<ToolCall, String> {
    let call = json::fields(value).ok_or_else(|| "a tool call must be an object".to_string())?;
    if let Some(kind) = json::field(call, "type").and_then(Json::as_str)
        && kind != "function"
    {
        return Err(format!("unsupported tool call type `{kind}`"));
    }
    let id = json::string(call, "id")?.to_string();
    let function = json::required(call, "function").and_then(|value| {
        json::fields(value).ok_or_else(|| "field `function` must be an object".to_string())
    })?;
    let name = json::string(function, "name")?.to_string();
    let arguments = match json::required(function, "arguments")? {
        Json::Str(text) => text.clone(),
        value if json::fields(value).is_some() => value.to_compact(),
        _ => return Err("field `function.arguments` must be a string or an object".to_string()),
    };
    Ok(ToolCall {
        id,
        name,
        arguments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// A stream that answers with a canned response and swallows the request.
    struct Canned {
        response: Cursor<Vec<u8>>,
        /// Hand the bytes over this many at a time, to exercise reads that split a frame.
        step: usize,
    }

    impl Canned {
        fn new(response: Vec<u8>) -> Self {
            Self {
                response: Cursor::new(response),
                step: usize::MAX,
            }
        }
    }

    impl Read for Canned {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let end = buf.len().min(self.step);
            self.response.read(&mut buf[..end])
        }
    }

    impl Write for Canned {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn respond(status_line: &str, body: &[u8]) -> Vec<u8> {
        let mut out = format!(
            "{status_line}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .into_bytes();
        out.extend_from_slice(body);
        out
    }

    fn exchange_with(response: Vec<u8>) -> Result<(u16, String), ProviderError> {
        exchange(&mut Canned::new(response))
    }

    fn exchange(stream: &mut Canned) -> Result<(u16, String), ProviderError> {
        let (head, buffered) = send(stream, "POST", ("h", 80), "/p", "{}", &[])?;
        let text = whole_body(stream, &head, buffered)?;
        Ok((head.status, text))
    }

    #[test]
    fn an_error_body_cut_inside_a_multibyte_character_does_not_panic() {
        // 4095 ASCII bytes, then a two-byte character straddling the 4096-byte cut.
        let mut body = "a".repeat(ERROR_BODY_BYTES - 1).into_bytes();
        body.extend_from_slice("\u{e9}tail".as_bytes());
        let error = exchange_with(respond("HTTP/1.1 500 Internal Server Error", &body))
            .expect_err("a 500 is an error");
        let ProviderError::Status(code, shown) = error else {
            panic!("expected a status error, got {error:?}");
        };
        assert_eq!(code, 500);
        assert_eq!(
            shown.len(),
            ERROR_BODY_BYTES - 1,
            "cut before the split character"
        );
        assert!(shown.chars().all(|c| c == 'a'));
    }

    #[test]
    fn an_error_body_of_invalid_utf8_is_shown_lossily_without_panicking() {
        let body = vec![0xFFu8; ERROR_BODY_BYTES * 2];
        let error = exchange_with(respond("HTTP/1.1 502 Bad Gateway", &body)).expect_err("error");
        let ProviderError::Status(502, shown) = error else {
            panic!("expected a 502 status error, got {error:?}");
        };
        assert!(shown.len() <= ERROR_BODY_BYTES);
        assert!(shown.starts_with('\u{fffd}'));
    }

    #[test]
    fn a_short_error_body_is_kept_whole() {
        let error =
            exchange_with(respond("HTTP/1.1 401 Unauthorized", b"bad key")).expect_err("error");
        assert!(matches!(error, ProviderError::Status(401, ref b) if b == "bad key"));
    }

    fn chunked(status_line: &str, chunks: &[&str]) -> Vec<u8> {
        let mut out =
            format!("{status_line}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n")
                .into_bytes();
        for chunk in chunks {
            out.extend_from_slice(format!("{:x}\r\n{chunk}\r\n", chunk.len()).as_bytes());
        }
        out.extend_from_slice(b"0\r\n\r\n");
        out
    }

    #[test]
    fn a_chunked_success_body_is_reassembled() {
        let response = chunked("HTTP/1.1 200 OK", &["{\"a\":", "1}"]);
        let (status, text) = exchange_with(response).expect("chunked body");
        assert_eq!(status, 200);
        assert_eq!(text, "{\"a\":1}");
    }

    #[test]
    fn a_chunked_body_survives_being_delivered_one_byte_at_a_time() {
        let response = chunked("HTTP/1.1 200 OK", &["hello ", "world"]);
        let mut stream = Canned::new(response);
        stream.step = 1;
        let (_, text) = exchange(&mut stream).expect("dribbled body");
        assert_eq!(text, "hello world");
    }

    #[test]
    fn chunk_extensions_and_trailers_are_tolerated() {
        let mut response =
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5;ext=1\r\nhello\r\n0\r\nX-Trailer: 1\r\n\r\n"
                .to_vec();
        let (_, text) = exchange_with(std::mem::take(&mut response)).expect("body");
        assert_eq!(text, "hello");
    }

    #[test]
    fn a_chunked_429_is_a_status_error_so_it_can_be_retried() {
        let error = exchange_with(chunked("HTTP/1.1 429 Too Many Requests", &["slow down"]))
            .expect_err("429");
        assert!(matches!(error, ProviderError::Status(429, ref b) if b == "slow down"));
    }

    #[test]
    fn a_malformed_chunked_error_body_still_reports_the_status() {
        let response =
            b"HTTP/1.1 503 Service Unavailable\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n"
                .to_vec();
        let error = exchange_with(response).expect_err("503");
        assert!(matches!(error, ProviderError::Status(503, _)), "{error:?}");
    }

    #[test]
    fn a_malformed_chunked_success_body_is_an_error() {
        let response = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n".to_vec();
        let error = exchange_with(response).expect_err("bad size");
        assert!(matches!(error, ProviderError::Malformed(_)), "{error:?}");
    }

    #[test]
    fn a_truncated_chunked_success_body_is_an_error() {
        let response = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhel".to_vec();
        let error = exchange_with(response).expect_err("short");
        assert!(matches!(error, ProviderError::Malformed(_)), "{error:?}");
    }

    #[test]
    fn a_body_with_no_length_runs_until_the_connection_closes() {
        let response = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{\"ok\":true}".to_vec();
        let (_, text) = exchange_with(response).expect("read to close");
        assert_eq!(text, "{\"ok\":true}");
    }

    #[test]
    fn conflicting_content_lengths_are_refused() {
        let response =
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Length: 3\r\n\r\nabc".to_vec();
        let error = exchange_with(response).expect_err("conflict");
        assert!(matches!(error, ProviderError::Malformed(_)), "{error:?}");
    }

    #[test]
    fn an_oversized_success_body_is_a_limit_error_but_an_oversized_error_body_keeps_its_status() {
        let declared = MAX_BODY_BYTES + 1;
        let ok = format!("HTTP/1.1 200 OK\r\nContent-Length: {declared}\r\n\r\n").into_bytes();
        assert!(matches!(exchange_with(ok), Err(ProviderError::Limit(_))));
        let mut bad =
            format!("HTTP/1.1 500 Oops\r\nContent-Length: {declared}\r\n\r\n").into_bytes();
        bad.extend(std::iter::repeat_n(b'x', ERROR_BODY_BYTES * 2));
        let error = exchange_with(bad).expect_err("500");
        assert!(matches!(error, ProviderError::Status(500, ref b) if b.len() == ERROR_BODY_BYTES));
    }
}
