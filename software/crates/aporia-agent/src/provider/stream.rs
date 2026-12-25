//! A reply read while the model writes it (server-sent events).
//!
//! Waiting for a whole answer means that nobody can see a reply that never ends, or stop it: live run 29
//! lost 31 minutes to one. Read piece by piece, the host can say how much was written, and close the
//! connection when the reply loops or outgrows [`MAX_REPLY_BYTES`]; servers stop generating when it closes.

use super::repetition::Repetition;
use super::wire::{self, Framing, MAX_BODY_BYTES};
use super::{ModelResponse, ProviderError, ToolCall, Watch};
use crate::json;
use aporia_store::Json;
use std::fmt::Write as _;
use std::io::Read;

/// The most a model may write in one reply, reasoning included.
pub(super) const MAX_REPLY_BYTES: u64 = 1024 * 1024;

/// What a server means by `finish_reason: length`.
pub(super) const CUT_BY_SERVER: &str =
    "the server ended it at its limit on tokens or at the end of the model's window";

/// A response body, piece by piece.
pub(super) struct Pieces<'a, S> {
    stream: &'a mut S,
    raw: Vec<u8>,
    framing: Framing,
    /// Bytes of the current chunk that are still to come, when the body is chunked.
    in_chunk: usize,
    /// Whether the line end after a chunk is still to be skipped.
    after_chunk: bool,
}

impl<'a, S: Read> Pieces<'a, S> {
    pub fn new(stream: &'a mut S, buffered: Vec<u8>, framing: Framing) -> Self {
        Self {
            stream,
            raw: buffered,
            framing,
            in_chunk: 0,
            after_chunk: false,
        }
    }

    /// Whether another read brought bytes.
    fn more(&mut self) -> Result<bool, ProviderError> {
        Ok(wire::fill(self.stream, &mut self.raw, "reading the reply")? > 0)
    }

    /// The next bytes of the body; none at its end, or when the server closed early.
    fn next(&mut self) -> Result<Option<Vec<u8>>, ProviderError> {
        match self.framing {
            Framing::Chunked => self.next_of_chunks(),
            Framing::UntilClose => {
                if self.raw.is_empty() && !self.more()? {
                    return Ok(None);
                }
                Ok(Some(std::mem::take(&mut self.raw)))
            }
            Framing::Length(left) => {
                if left == 0 || (self.raw.is_empty() && !self.more()?) {
                    return Ok(None);
                }
                let take = usize::try_from(left).map_or(self.raw.len(), |n| n.min(self.raw.len()));
                self.framing = Framing::Length(left - take as u64);
                Ok(Some(self.raw.drain(..take).collect()))
            }
        }
    }

    fn next_of_chunks(&mut self) -> Result<Option<Vec<u8>>, ProviderError> {
        const MAX_SIZE_LINE: usize = 1024;
        while self.in_chunk == 0 {
            if self.after_chunk {
                while self.raw.len() < 2 {
                    if !self.more()? {
                        return Ok(None);
                    }
                }
                if !self.raw.starts_with(b"\r\n") {
                    return Err(ProviderError::Malformed(
                        "a chunk is not followed by CRLF".to_string(),
                    ));
                }
                self.raw.drain(..2);
                self.after_chunk = false;
            }
            let Some(end) = wire::find(&self.raw, b"\r\n") else {
                if self.raw.len() > MAX_SIZE_LINE {
                    return Err(ProviderError::Malformed(
                        "a chunk size line is too long".to_string(),
                    ));
                }
                if !self.more()? {
                    return Ok(None);
                }
                continue;
            };
            let line = String::from_utf8_lossy(&self.raw[..end]).to_string();
            let size = line.split(';').next().unwrap_or("").trim();
            self.in_chunk = usize::from_str_radix(size, 16)
                .map_err(|_| ProviderError::Malformed(format!("`{size}` is not a chunk size")))?;
            self.raw.drain(..end + 2);
            if self.in_chunk == 0 {
                return Ok(None);
            }
        }
        if self.raw.is_empty() && !self.more()? {
            return Ok(None);
        }
        let take = self.in_chunk.min(self.raw.len());
        self.in_chunk -= take;
        self.after_chunk = self.in_chunk == 0;
        Ok(Some(self.raw.drain(..take).collect()))
    }
}

/// Read a streamed reply to its end, or to the point where it has to be cut. `watch` hears what
/// the model writes.
///
/// # Errors
/// The server's own error, a connection that closed in the middle, or events that make no reply.
pub(super) fn read_reply<S: Read>(
    pieces: &mut Pieces<'_, S>,
    watch: &mut Watch<'_>,
) -> Result<ModelResponse, ProviderError> {
    let mut reply = Reply::default();
    let mut line = Vec::new();
    loop {
        let piece = match pieces.next() {
            Ok(Some(piece)) => piece,
            Ok(None) => {
                reply.line(&line)?;
                break;
            }
            // Everything has been said; a server that then keeps the line open takes nothing back.
            Err(_) if reply.ended => break,
            Err(error) => return Err(error),
        };
        for byte in piece {
            if byte != b'\n' {
                line.push(byte);
                continue;
            }
            let done = reply.line(&line)?;
            line.clear();
            if done || reply.cut.is_some() {
                watch(reply.bytes, &std::mem::take(&mut reply.fresh));
                return reply.finish();
            }
        }
        if line.len() as u64 > MAX_BODY_BYTES {
            return Err(ProviderError::Limit(format!(
                "one event of the reply exceeds {MAX_BODY_BYTES} bytes"
            )));
        }
        watch(reply.bytes, &std::mem::take(&mut reply.fresh));
    }
    if !reply.ended {
        return Err(ProviderError::Unreachable(format!(
            "the endpoint closed in the middle of a reply, after {} bytes of it",
            reply.bytes
        )));
    }
    reply.finish()
}

/// A reply being put together.
#[derive(Default)]
struct Reply {
    content: String,
    /// Each call with the `index` its server gave it.
    calls: Vec<(Option<u64>, ToolCall)>,
    /// Everything the model wrote, reasoning included.
    bytes: u64,
    /// The part of the text and the calls that `watch` has not heard yet.
    fresh: String,
    repetition: Repetition,
    /// The server said why the reply ended.
    ended: bool,
    cut: Option<String>,
}

impl Reply {
    /// One line of the event stream; true at the end marker.
    fn line(&mut self, line: &[u8]) -> Result<bool, ProviderError> {
        // Only `data` carries anything here: comments keep the connection alive, and the names of events
        // and their ids are not used by this protocol.
        let line = String::from_utf8_lossy(line);
        let Some(data) = line.trim_end_matches('\r').strip_prefix("data:") else {
            return Ok(false);
        };
        let data = data.trim();
        if data == "[DONE]" {
            self.ended = true;
            return Ok(true);
        }
        if data.is_empty() {
            return Ok(false);
        }
        let event = Json::parse(data).map_err(|error| {
            ProviderError::Malformed(format!("an event of the reply is not JSON: {error}"))
        })?;
        self.event(&event)?;
        Ok(false)
    }

    fn event(&mut self, event: &Json) -> Result<(), ProviderError> {
        let fields = json::fields(event).ok_or_else(|| {
            ProviderError::Malformed("an event of the reply is not an object".to_string())
        })?;
        if let Some(error) = json::field(fields, "error").filter(|e| **e != Json::Null) {
            let code = json::fields(error)
                .and_then(|error| json::field(error, "code"))
                .and_then(Json::as_u64)
                .and_then(|code| u16::try_from(code).ok())
                .unwrap_or(500);
            return Err(ProviderError::Status(
                code,
                wire::excerpt(error.to_compact()),
            ));
        }
        // The last event of some servers carries only the token counts.
        let Some(choice) = json::field(fields, "choices")
            .and_then(Json::as_array)
            .and_then(|choices| choices.first())
            .and_then(json::fields)
        else {
            return Ok(());
        };
        if let Some(delta) = json::field(choice, "delta").and_then(json::fields) {
            self.delta(delta)?;
        }
        if let Some(reason) = json::field(choice, "finish_reason").and_then(Json::as_str) {
            self.ended = true;
            if reason == "length" && self.cut.is_none() {
                self.cut = Some(CUT_BY_SERVER.to_string());
            }
        }
        Ok(())
    }

    fn delta(&mut self, delta: &[(String, Json)]) -> Result<(), ProviderError> {
        // A model's reasoning is not kept, but a loop in it is a loop.
        for name in ["reasoning_content", "reasoning"] {
            if let Some(text) = json::field(delta, name).and_then(Json::as_str) {
                self.wrote(text);
                break;
            }
        }
        match json::field(delta, "content") {
            None | Some(Json::Null) => {}
            Some(Json::Str(text)) => {
                self.content.push_str(text);
                self.fresh.push_str(text);
                self.wrote(text);
            }
            Some(_) => {
                return Err(ProviderError::Malformed(
                    "message content is not a string; content parts are not supported".to_string(),
                ));
            }
        }
        for call in json::field(delta, "tool_calls")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
            .filter_map(json::fields)
        {
            self.call(call);
        }
        Ok(())
    }

    /// A piece of a tool call. The first piece carries the id and the name, and later ones the arguments.
    fn call(&mut self, piece: &[(String, Json)]) {
        let index = json::field(piece, "index").and_then(Json::as_u64);
        let id = json::field(piece, "id")
            .and_then(Json::as_str)
            .unwrap_or("");
        let function = json::field(piece, "function").and_then(json::fields);
        let part = |name| function.and_then(|function| json::field(function, name));
        let name = part("name").and_then(Json::as_str).unwrap_or("");
        let arguments = match part("arguments") {
            Some(Json::Str(text)) => text.clone(),
            Some(value @ Json::Obj(_)) => value.to_compact(),
            _ => String::new(),
        };
        // Some servers leave the index out or give every call the same one; a new id is a new call.
        let known = self.calls.iter().rposition(|(at, call)| {
            (index.is_none() || *at == index)
                && (id.is_empty() || call.id.is_empty() || call.id == id)
        });
        let at = known.unwrap_or_else(|| {
            self.calls.push((
                index,
                ToolCall {
                    id: String::new(),
                    name: String::new(),
                    arguments: String::new(),
                },
            ));
            self.calls.len() - 1
        });
        let call = &mut self.calls[at].1;
        if call.id.is_empty() {
            call.id.push_str(id);
        }
        if call.name.is_empty() {
            call.name.push_str(name);
        }
        call.arguments.push_str(&arguments);
        if known.is_none() {
            let _ = write!(self.fresh, "\n[call {name}] ");
            self.wrote(name);
        }
        self.fresh.push_str(&arguments);
        self.wrote(&arguments);
    }

    /// Count what the model wrote, and see whether that is enough.
    fn wrote(&mut self, text: &str) {
        self.bytes += text.len() as u64;
        if self.cut.is_some() {
            return;
        }
        if self.repetition.feed(text) {
            self.cut = Some(format!(
                "after {} bytes it was repeating itself",
                self.bytes
            ));
        } else if self.bytes > MAX_REPLY_BYTES {
            self.cut = Some(format!("it was longer than {MAX_REPLY_BYTES} bytes"));
        }
    }

    fn finish(self) -> Result<ModelResponse, ProviderError> {
        let mut tool_calls: Vec<ToolCall> = self.calls.into_iter().map(|(_, call)| call).collect();
        if self.cut.is_some() {
            tool_calls.retain(|call| !call.id.is_empty() && !call.name.is_empty());
        }
        if let Some(at) = tool_calls
            .iter()
            .position(|call| call.id.is_empty() || call.name.is_empty())
        {
            return Err(ProviderError::Malformed(format!(
                "tool_calls[{at}]: it has no id or no name"
            )));
        }
        let content = Some(self.content).filter(|text| !text.is_empty());
        if content.is_none() && tool_calls.is_empty() && self.cut.is_none() {
            return Err(ProviderError::Malformed(wire::NOTHING_SAID.to_string()));
        }
        Ok(ModelResponse {
            content,
            tool_calls,
            cut: self.cut,
        })
    }
}
