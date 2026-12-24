use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{
    Router,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    routing::post,
};
use serde_json::{Value, json};

pub const LEAKY_MODEL_BODY: &str = "upstream detail that must never travel";

#[derive(Debug, Clone, PartialEq)]
pub enum GeminiBehavior {
    Reply(Value),
    Status(u16),
    BrokenJson,
    Slow(Duration),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeminiCall {
    pub model: String,
    pub key: Option<String>,
    pub body: Value,
}

#[derive(Default)]
struct Script {
    queued: Mutex<VecDeque<GeminiBehavior>>,
    calls: Mutex<Vec<GeminiCall>>,
}

#[derive(Clone)]
pub struct FakeGeminiApi {
    pub base_url: String,
    script: Arc<Script>,
}

#[must_use]
pub fn gemini_text(text: &str) -> Value {
    json!({ "candidates": [{ "content": { "role": "model", "parts": [{ "text": text }] } }] })
}

async fn respond(
    State(script): State<Arc<Script>>,
    Path(target): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, String) {
    script.calls.lock().expect("calls lock").push(GeminiCall {
        model: target.split(':').next().unwrap_or_default().to_owned(),
        key: headers
            .get("x-goog-api-key")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        body: serde_json::from_slice(&body).unwrap_or(Value::Null),
    });
    let behavior = script.queued.lock().expect("queue lock").pop_front();
    match behavior.unwrap_or(GeminiBehavior::Status(500)) {
        GeminiBehavior::Reply(value) => (StatusCode::OK, value.to_string()),
        GeminiBehavior::Status(code) => (
            StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            LEAKY_MODEL_BODY.to_owned(),
        ),
        GeminiBehavior::BrokenJson => (StatusCode::OK, "{\"candidates\": [".to_owned()),
        GeminiBehavior::Slow(wait) => {
            tokio::time::sleep(wait).await;
            (StatusCode::OK, gemini_text("terlambat").to_string())
        }
    }
}

impl FakeGeminiApi {
    pub async fn start(behaviors: impl IntoIterator<Item = GeminiBehavior>) -> Self {
        let script = Arc::new(Script::default());
        script.queued.lock().expect("queue lock").extend(behaviors);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("a free port exists");
        let address = listener.local_addr().expect("address is known");
        let router = Router::new()
            .route("/v1beta/models/{target}", post(respond))
            .with_state(Arc::clone(&script));
        tokio::spawn(async move { axum::serve(listener, router).await });
        Self {
            base_url: format!("http://{address}/v1beta"),
            script,
        }
    }

    #[must_use]
    pub fn calls(&self) -> Vec<GeminiCall> {
        self.script.calls.lock().expect("calls lock").clone()
    }
}
