//! The model-provider boundary.
//!
//! Everything above this module speaks one small transcript type. Everything below it is a
//! particular way of getting a reply: a committed transcript for tests and the offline demo, or an
//! OpenAI-compatible HTTP endpoint for a model that is actually running. Replacing the model must
//! not require touching the orchestrator, the tools or the record.

pub mod http;
pub mod https;
pub mod proxy;
pub mod repetition;
pub mod scripted;
pub mod spec;
mod stream;
pub mod wire;

use aporia_store::Json;
use std::fmt;

/// Who said it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

impl Role {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
        }
    }
}

/// A tool the model may call, in the shape the provider boundary carries.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    pub parameters: Json,
}

/// One request from the model's side of the conversation.
#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub role: Role,
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    /// Set on a tool result: the id of the call it answers.
    pub tool_call_id: Option<String>,
}

impl Message {
    #[must_use]
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: Role::System,
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
        }
    }

    #[must_use]
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
        }
    }

    #[must_use]
    pub fn assistant(content: impl Into<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: Role::Assistant,
            content: content.into(),
            tool_calls,
            tool_call_id: None,
        }
    }

    #[must_use]
    pub fn tool(call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: Role::Tool,
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: Some(call_id.into()),
        }
    }
}

/// One call the model asked for. `arguments` is the raw JSON text, so a provider cannot quietly
/// re-type an argument on its way to the validator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// What the model was asked.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelRequest {
    pub messages: Vec<Message>,
    pub tools: Vec<ToolSchema>,
}

/// What the model answered.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelResponse {
    pub content: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    /// Why the reply ends before the model ended it, when it does. Its last call may be incomplete.
    pub cut: Option<String>,
}

impl ModelResponse {
    #[must_use]
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            content: Some(content.into()),
            tool_calls: Vec::new(),
            cut: None,
        }
    }

    #[must_use]
    pub fn calls(calls: Vec<ToolCall>) -> Self {
        Self {
            content: None,
            tool_calls: calls,
            cut: None,
        }
    }
}

/// Whether an error answer says the request was longer than the model's window, in the words servers use.
fn overflows_the_window(code: u16, body: &str) -> bool {
    if !matches!(code, 400 | 413 | 422) {
        return false;
    }
    let body = body.to_ascii_lowercase();
    // The phrases servers use (OpenAI-compatible servers, llama.cpp, vLLM, Anthropic-style APIs), not any
    // body that happens to mention a context: an invalid `context_size` is a different mistake.
    [
        "maximum context length",
        // llama.cpp's own server, seen in live run 29.
        "exceeds the available context size",
        "exceed_context_size_error",
        "context length exceeded",
        "context_length_exceeded",
        "exceeds the context window",
        "exceed the context window",
        "context window is exceeded",
        "prompt is too long",
        "too many tokens",
        "requested tokens exceed",
    ]
    .iter()
    .any(|phrase| body.contains(phrase))
}

/// Why the boundary could not produce an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderError {
    /// A scripted transcript ran out. Never turned into a fabricated reply.
    Exhausted,
    /// The provider's answer was not what the boundary promised.
    Malformed(String),
    /// A streamed answer whose events make no reply; the same server may still answer well in one piece.
    Stream(String),
    /// The endpoint could not be reached at all.
    Unreachable(String),
    /// The endpoint answered with a non-success status.
    Status(u16, String),
    /// No answer within the provider's time limit.
    Timeout,
    /// An answer larger than the boundary will carry.
    Limit(String),
}

impl ProviderError {
    /// Whether the request was refused for being longer than the model's window, so that a shorter one may do.
    #[must_use]
    pub fn is_too_long(&self) -> bool {
        matches!(self, Self::Status(code, body) if overflows_the_window(*code, body))
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exhausted => write!(f, "the scripted transcript has no further responses"),
            Self::Malformed(reason) => write!(f, "the provider's answer is not usable: {reason}"),
            Self::Stream(reason) => {
                write!(f, "the provider's streamed answer is not usable: {reason}")
            }
            Self::Unreachable(reason) => {
                write!(f, "the provider endpoint is unreachable: {reason}")
            }
            Self::Status(code, body) => {
                write!(f, "the provider answered {code}: {body}")?;
                if overflows_the_window(*code, body) {
                    // Two real runs (#87) ended this way on an 8 192-token server and the message said
                    // only what the server said. `--context-limit-kb` bounds the conversation, not the
                    // system prompt and the tool definitions, which are several thousand tokens of their
                    // own, so a small window needs a small limit.
                    write!(
                        f,
                        " [if the request did not fit the model's context window, lower --context-limit-kb (it bounds the conversation, not the system prompt and tool definitions, which take several thousand tokens of their own) or serve the model with a larger window]"
                    )?;
                }
                Ok(())
            }
            Self::Timeout => write!(f, "the provider did not answer in time"),
            Self::Limit(reason) => write!(f, "the provider's answer exceeds a limit: {reason}"),
        }
    }
}

impl std::error::Error for ProviderError {}

/// Hears a reply while it is written: how many bytes there are, reasoning included, and what is new in its
/// text and tool calls. Reasoning is counted and not passed on.
pub type Watch<'a> = dyn FnMut(u64, &str) + 'a;

/// The one seam between the application and a language model.
pub trait ModelProvider {
    fn complete(&mut self, request: &ModelRequest) -> Result<ModelResponse, ProviderError>;

    /// [`Self::complete`], telling `watch` what the model has written so far, for a provider that sees the
    /// reply while it is written.
    ///
    /// # Errors
    /// Those of [`Self::complete`].
    fn complete_watched(
        &mut self,
        request: &ModelRequest,
        watch: &mut Watch<'_>,
    ) -> Result<ModelResponse, ProviderError> {
        let _ = watch;
        self.complete(request)
    }

    /// A stable description for the record: which provider, and which transcript or endpoint.
    fn describe(&self) -> String;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_saying_the_request_is_too_long_gets_the_remedy_appended() {
        for (code, body) in [
            (
                400,
                r#"{"error":{"message":"This model's maximum context length is 8192 tokens. However, you requested 8193 tokens"}}"#,
            ),
            (
                400,
                r#"{"error":{"code":400,"message":"request (20717 tokens) exceeds the available context size (20480 tokens), try increasing it","type":"exceed_context_size_error"}}"#,
            ),
            (413, "prompt is too long: 9000 tokens > 8192"),
            (400, "the context window is exceeded"),
            (422, r#"{"error":{"code":"context_length_exceeded"}}"#),
        ] {
            let text = ProviderError::Status(code, body.to_string()).to_string();
            assert!(
                text.contains("lower --context-limit-kb"),
                "{code} {body}: {text}"
            );
        }
    }

    #[test]
    fn an_unrelated_error_does_not_get_advice_about_the_window() {
        for (code, body) in [
            (400, "bad json"),
            (400, r#"{"error":"invalid value for context_size"}"#),
            (400, "max_tokens must be positive; the context is fine"),
            (500, "maximum context length"),
            (401, "invalid key"),
        ] {
            let text = ProviderError::Status(code, body.to_string()).to_string();
            assert!(
                !text.contains("--context-limit-kb"),
                "{code} {body}: {text}"
            );
        }
    }
}
