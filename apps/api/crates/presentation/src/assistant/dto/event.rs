use axum::response::sse::Event;
use pandu_application::approval::ApprovalView;
use pandu_application::assistant::{AssistantEvent, MapEffect};
use serde_json::{Value, json};

use super::conversation::{TurnMapResponse, TurnMenuResponse};
use crate::approval::dto::ApprovalResponse;

fn map_effect(effect: &MapEffect) -> Value {
    json!(TurnMapResponse::from(effect))
}

fn approval(view: &ApprovalView) -> Value {
    let response = ApprovalResponse::from(view);
    json!({
        "approvalId": response.id,
        "kind": response.kind,
        "title": response.title,
        "description": response.description,
        "details": response.details,
    })
}

#[must_use]
pub fn wire(event: &AssistantEvent) -> (&'static str, Value) {
    match event {
        AssistantEvent::Conversation(id) => ("conversation", json!({ "conversationId": id })),
        AssistantEvent::Plan(steps) => {
            let steps: Vec<Value> = steps
                .iter()
                .map(|step| json!({ "id": step.id, "title": step.title }))
                .collect();
            ("plan", json!({ "steps": steps }))
        }
        AssistantEvent::Step {
            id,
            status,
            detail,
            map,
        } => (
            "step",
            json!({
                "id": id,
                "status": status.as_str(),
                "detail": detail,
                "map": map.as_ref().map(map_effect),
            }),
        ),
        AssistantEvent::Production(rows) => {
            let rows: Vec<TurnMenuResponse> = rows.iter().map(TurnMenuResponse::from).collect();
            ("production", json!({ "rows": rows }))
        }
        AssistantEvent::Approval(view) => ("approval", approval(view)),
        AssistantEvent::SignIn(prompt) => (
            "signin",
            json!({ "title": prompt.title, "description": prompt.description }),
        ),
        AssistantEvent::Answer { text, mode } => {
            ("answer", json!({ "text": text, "mode": mode.as_str() }))
        }
        AssistantEvent::Error(message) => ("error", json!({ "message": message })),
    }
}

pub fn sse_event(event: &AssistantEvent) -> Event {
    let (name, data) = wire(event);
    Event::default().event(name).data(data.to_string())
}
