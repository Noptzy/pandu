use std::collections::VecDeque;
use std::future::ready;
use std::sync::{Arc, Mutex};

use pandu_application::assistant::{ModelClient, ModelError, ModelReply, ModelRequest, ToolCall};
use serde_json::{Value, json};

#[derive(Default)]
struct State {
    queued: Mutex<VecDeque<Result<ModelReply, ModelError>>>,
    fallback: Mutex<Option<ModelReply>>,
    requests: Mutex<Vec<ModelRequest>>,
}

#[derive(Clone, Default)]
pub struct FakeModel {
    configured: bool,
    state: Arc<State>,
}

impl FakeModel {
    #[must_use]
    pub fn unconfigured() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn replying(replies: impl IntoIterator<Item = Result<ModelReply, ModelError>>) -> Self {
        let model = Self {
            configured: true,
            state: Arc::default(),
        };
        model
            .state
            .queued
            .lock()
            .expect("queue lock")
            .extend(replies);
        model
    }

    #[must_use]
    pub fn repeating(reply: ModelReply) -> Self {
        let model = Self::replying([]);
        *model.state.fallback.lock().expect("fallback lock") = Some(reply);
        model
    }

    #[must_use]
    pub fn requests(&self) -> Vec<ModelRequest> {
        self.state.requests.lock().expect("requests lock").clone()
    }

    fn next(&self, request: &ModelRequest) -> Result<ModelReply, ModelError> {
        self.state
            .requests
            .lock()
            .expect("requests lock")
            .push(request.clone());
        let queued = self.state.queued.lock().expect("queue lock").pop_front();
        queued.unwrap_or_else(|| {
            let fallback = self.state.fallback.lock().expect("fallback lock").clone();
            fallback.ok_or(ModelError::Unavailable)
        })
    }
}

impl ModelClient for FakeModel {
    fn is_configured(&self) -> bool {
        self.configured
    }

    fn generate(
        &self,
        request: &ModelRequest,
    ) -> impl Future<Output = Result<ModelReply, ModelError>> + Send {
        ready(self.next(request))
    }
}

#[must_use]
pub fn tool_reply(calls: &[(&str, Value)]) -> ModelReply {
    let parts: Vec<Value> = calls
        .iter()
        .map(|(name, args)| {
            json!({
                "functionCall": { "name": name, "args": args },
                "thoughtSignature": "tanda-pikiran",
            })
        })
        .collect();
    ModelReply {
        text: None,
        calls: calls
            .iter()
            .map(|(name, args)| ToolCall {
                id: None,
                name: (*name).to_owned(),
                args: args.clone(),
            })
            .collect(),
        content: json!({ "role": "model", "parts": parts }),
    }
}

#[must_use]
pub fn text_reply(text: &str) -> ModelReply {
    ModelReply {
        text: Some(text.to_owned()),
        calls: Vec::new(),
        content: json!({ "role": "model", "parts": [{ "text": text }] }),
    }
}
