use pandu_application::assistant::{
    ModelError, ModelMessage, ModelReply, ModelRequest, ToolCall, ToolResult,
};
use serde_json::{Map, Value, json};

fn said(role: &str, text: &str) -> Value {
    json!({ "role": role, "parts": [{ "text": text }] })
}

fn returned(result: &ToolResult) -> Value {
    let mut response = json!({ "name": result.name, "response": result.response });
    if let Some(id) = &result.id {
        response["id"] = json!(id);
    }
    json!({ "functionResponse": response })
}

fn content(message: &ModelMessage) -> Value {
    match message {
        ModelMessage::User(text) => said("user", text),
        ModelMessage::Assistant(text) => said("model", text),
        ModelMessage::Calls(echo) => echo.clone(),
        ModelMessage::Results(results) => json!({
            "role": "user",
            "parts": results.iter().map(returned).collect::<Vec<_>>(),
        }),
    }
}

#[must_use]
pub fn request_body(request: &ModelRequest) -> Value {
    let mut body = json!({
        "systemInstruction": { "parts": [{ "text": request.instruction }] },
        "contents": request.messages.iter().map(content).collect::<Vec<_>>(),
    });
    if !request.tools.is_empty() {
        let declarations: Vec<Value> = request
            .tools
            .iter()
            .map(|tool| {
                json!({
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": tool.parameters,
                })
            })
            .collect();
        body["tools"] = json!([{ "functionDeclarations": declarations }]);
    }
    body
}

fn call(function: &Value) -> Result<ToolCall, ModelError> {
    let name = function
        .get("name")
        .and_then(Value::as_str)
        .ok_or(ModelError::Malformed)?;
    Ok(ToolCall {
        id: function
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        name: name.to_owned(),
        args: function
            .get("args")
            .cloned()
            .unwrap_or_else(|| Value::Object(Map::new())),
    })
}

pub fn parse_reply(body: &[u8]) -> Result<ModelReply, ModelError> {
    let reply: Value = serde_json::from_slice(body).map_err(|_| ModelError::Malformed)?;
    let content = reply
        .pointer("/candidates/0/content")
        .ok_or(ModelError::Malformed)?;
    let parts = content
        .get("parts")
        .and_then(Value::as_array)
        .ok_or(ModelError::Malformed)?;
    let calls = parts
        .iter()
        .filter_map(|part| part.get("functionCall"))
        .map(call)
        .collect::<Result<Vec<_>, _>>()?;
    let text: String = parts
        .iter()
        .filter(|part| part.get("thought").and_then(Value::as_bool) != Some(true))
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect();
    let text = Some(text).filter(|text| !text.trim().is_empty());
    if calls.is_empty() && text.is_none() {
        return Err(ModelError::Malformed);
    }
    Ok(ModelReply {
        text,
        calls,
        content: content.clone(),
    })
}
