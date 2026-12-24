use pandu_application::assistant::{
    ModelError, ModelMessage, ModelRequest, ToolDeclaration, ToolResult,
};
use pandu_infrastructure::model::gemini_wire::{parse_reply, request_body};
use serde_json::{Value, json};

fn body(parts: &Value) -> Vec<u8> {
    json!({"candidates": [{"content": {"role": "model", "parts": parts}}]})
        .to_string()
        .into_bytes()
}

#[test]
fn a_request_carries_rules_history_results_and_tools() {
    let request = ModelRequest {
        instruction: "aturan".to_owned(),
        messages: vec![
            ModelMessage::User("tanya".to_owned()),
            ModelMessage::Assistant("jawab".to_owned()),
            ModelMessage::Calls(json!({"role": "model", "parts": []})),
            ModelMessage::Results(vec![ToolResult {
                id: Some("a1".to_owned()),
                name: "find_areas".to_owned(),
                response: json!({"result": 1}),
            }]),
        ],
        tools: vec![ToolDeclaration {
            name: "find_areas".to_owned(),
            description: "cari".to_owned(),
            parameters: json!({"type": "object"}),
        }],
    };

    let sent = request_body(&request);

    assert_eq!(sent["systemInstruction"]["parts"][0]["text"], "aturan");
    assert_eq!(sent["contents"][1]["role"], "model");
    assert_eq!(
        sent["contents"][3]["parts"][0]["functionResponse"]["id"],
        "a1"
    );
    assert_eq!(
        sent["tools"][0]["functionDeclarations"][0]["name"],
        "find_areas"
    );
}

#[test]
fn a_request_without_tools_sends_no_tool_field() {
    let request = ModelRequest {
        instruction: String::new(),
        messages: Vec::new(),
        tools: Vec::new(),
    };

    assert_eq!(request_body(&request).get("tools"), None);
}

#[test]
fn calls_are_read_and_thoughts_are_dropped() {
    let reply = parse_reply(&body(&json!([
        {"text": "rahasia", "thought": true},
        {"functionCall": {"name": "find_areas"}},
    ])))
    .unwrap();

    assert_eq!(reply.text, None);
    assert_eq!(reply.calls[0].name, "find_areas");
    assert_eq!(reply.calls[0].args, json!({}));
}

#[test]
fn unusable_replies_are_malformed() {
    let cases: [Vec<u8>; 6] = [
        Vec::new(),
        b"{".to_vec(),
        b"{}".to_vec(),
        body(&json!([])),
        body(&json!([{"text": "   "}])),
        body(&json!([{"functionCall": {"args": {}}}])),
    ];

    for case in cases {
        assert_eq!(parse_reply(&case), Err(ModelError::Malformed));
    }
}
