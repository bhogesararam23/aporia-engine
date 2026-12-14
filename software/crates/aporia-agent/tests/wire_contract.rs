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
    let encoded = aporia_agent::provider::wire::encode_request("m", &request);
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
