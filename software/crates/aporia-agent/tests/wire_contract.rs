//! What the agent puts on the wire, as opposed to what it accepts: the request body a provider receives.
//!
//! These are contracts a real server enforces and a lenient mock does not, so each one is here because a
//! real server refused something.

use aporia_store::Json;

#[test]
fn a_tool_calling_assistant_message_is_sent_with_a_string_content() {
    // #128: strict servers refuse `"content": null`. Every encoded message must carry a string.
    use aporia_agent::provider::{Message, ModelRequest, ToolCall};
    let call = ToolCall {
        id: "call-1".to_string(),
        name: "inspect_project".to_string(),
        arguments: "{}".to_string(),
    };
    let request = ModelRequest {
        messages: vec![
            Message::system("s"),
            Message::user("u"),
            Message::assistant("", vec![call]),
            Message::tool("call-1", "result"),
        ],
        tools: Vec::new(),
    };
    let encoded = aporia_agent::provider::wire::encode_request("m", &request, true);
    let messages = encoded
        .get("messages")
        .and_then(Json::as_array)
        .expect("messages");
    assert_eq!(messages.len(), 4);
    for message in messages {
        assert!(
            message.get("content").and_then(Json::as_str).is_some(),
            "a message was encoded without a string content: {}",
            message.to_compact()
        );
    }
    assert!(
        messages[2].get("tool_calls").is_some(),
        "the tool call must still be there"
    );
}

#[test]
fn a_call_that_was_cut_off_is_sent_back_as_valid_json() {
    // Live run 29: a reply ended inside a string, and llama.cpp's server answered every later request that held
    // the call with "Failed to parse tool call arguments as JSON".
    use aporia_agent::provider::{Message, ModelRequest, ToolCall};
    let sent = |arguments: &str| {
        let request = ModelRequest {
            messages: vec![Message::assistant(
                "",
                vec![ToolCall {
                    id: "call-1".to_string(),
                    name: "write_file".to_string(),
                    arguments: arguments.to_string(),
                }],
            )],
            tools: Vec::new(),
        };
        let encoded =
            aporia_agent::provider::wire::encode_request("m", &request, true).to_compact();
        let document = Json::parse(&encoded).expect("a request");
        let call = &document
            .get("messages")
            .and_then(Json::as_array)
            .expect("messages")[0]
            .get("tool_calls")
            .and_then(Json::as_array)
            .expect("calls")[0];
        call.get("function")
            .and_then(|function| function.get("arguments"))
            .and_then(Json::as_str)
            .expect("arguments")
            .to_string()
    };
    let whole = r#"{ "path": "a.js", "content": "x" }"#;
    assert_eq!(sent(whole), whole, "a good call is sent exactly as it was");
    for broken in [
        format!(r#"{{"path":"a.js","content":"{}"#, "é".repeat(5000)),
        String::new(),
        "[1]".to_string(),
    ] {
        let arguments = sent(&broken);
        assert!(arguments.len() < 600, "{}", arguments.len());
        let object = Json::parse(&arguments).expect("valid JSON");
        assert!(object.get("not_valid_json").is_some(), "{arguments}");
    }
}
