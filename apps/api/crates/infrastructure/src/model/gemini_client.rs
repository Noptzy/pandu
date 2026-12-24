use std::time::Duration;

use pandu_application::assistant::{ModelClient, ModelError, ModelReply, ModelRequest};
use reqwest::{Client, Response, StatusCode, header::HeaderValue, redirect::Policy};
use serde_json::Value;

use super::gemini_wire::{parse_reply, request_body};
use crate::config::Secret;

pub const GEMINI_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const CALL_TIMEOUT: Duration = Duration::from_secs(20);
pub const CHAIN_BUDGET: Duration = Duration::from_secs(40);
pub const MAX_REPLY_BYTES: usize = 1024 * 1024;
const API_KEY_HEADER: &str = "x-goog-api-key";

#[derive(Debug, Clone)]
pub struct GeminiSettings {
    pub api_key: Option<Secret>,
    pub models: Vec<String>,
    pub base_url: String,
    pub call_timeout: Duration,
    pub chain_budget: Duration,
}

impl GeminiSettings {
    #[must_use]
    pub fn new(api_key: Option<Secret>, models: Vec<String>) -> Self {
        Self {
            api_key,
            models,
            base_url: GEMINI_BASE_URL.to_owned(),
            call_timeout: CALL_TIMEOUT,
            chain_budget: CHAIN_BUDGET,
        }
    }
}

enum Failure {
    TryNext(ModelError),
    Stop(ModelError),
}

impl From<reqwest::Error> for Failure {
    fn from(error: reqwest::Error) -> Self {
        Self::TryNext(if error.is_timeout() {
            ModelError::TimedOut
        } else {
            ModelError::Unavailable
        })
    }
}

fn refusal(status: StatusCode) -> Failure {
    match status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Failure::Stop(ModelError::Rejected),
        StatusCode::TOO_MANY_REQUESTS => Failure::TryNext(ModelError::Unavailable),
        other if other.is_server_error() => Failure::TryNext(ModelError::Unavailable),
        _ => Failure::TryNext(ModelError::Rejected),
    }
}

async fn bounded_body(mut response: Response) -> Result<Vec<u8>, Failure> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if body.len() + chunk.len() > MAX_REPLY_BYTES {
            return Err(Failure::TryNext(ModelError::Malformed));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn key_header(secret: &Secret) -> Option<HeaderValue> {
    let mut value = HeaderValue::from_str(secret.expose().trim()).ok()?;
    value.set_sensitive(true);
    Some(value).filter(|value| !value.is_empty())
}

#[derive(Clone)]
pub struct GeminiClient {
    client: Client,
    key: Option<HeaderValue>,
    models: Vec<String>,
    base_url: String,
    chain_budget: Duration,
}

impl GeminiClient {
    pub fn new(settings: GeminiSettings) -> Result<Self, ModelError> {
        let client = Client::builder()
            .timeout(settings.call_timeout)
            .redirect(Policy::none())
            .build()
            .map_err(|_| ModelError::Unavailable)?;
        Ok(Self {
            client,
            key: settings.api_key.as_ref().and_then(key_header),
            models: settings.models,
            base_url: settings.base_url,
            chain_budget: settings.chain_budget,
        })
    }

    async fn ask(
        &self,
        model: &str,
        key: &HeaderValue,
        body: &Value,
    ) -> Result<ModelReply, Failure> {
        let url = format!("{}/models/{model}:generateContent", self.base_url);
        let response = self
            .client
            .post(url)
            .header(API_KEY_HEADER, key.clone())
            .json(body)
            .send()
            .await?;
        let status = response.status();
        if !status.is_success() {
            tracing::warn!(model, status = status.as_u16(), "model menolak permintaan");
            return Err(refusal(status));
        }
        let bytes = bounded_body(response).await?;
        parse_reply(&bytes).map_err(Failure::TryNext)
    }

    async fn walk_chain(&self, key: &HeaderValue, body: &Value) -> Result<ModelReply, ModelError> {
        let mut last = ModelError::NotConfigured;
        for model in &self.models {
            match self.ask(model, key, body).await {
                Ok(reply) => return Ok(reply),
                Err(Failure::Stop(error)) => return Err(error),
                Err(Failure::TryNext(error)) => {
                    tracing::warn!(model = model.as_str(), %error, "coba model berikutnya");
                    last = error;
                }
            }
        }
        Err(last)
    }
}

impl ModelClient for GeminiClient {
    fn is_configured(&self) -> bool {
        self.key.is_some() && !self.models.is_empty()
    }

    async fn generate(&self, request: &ModelRequest) -> Result<ModelReply, ModelError> {
        let Some(key) = &self.key else {
            return Err(ModelError::NotConfigured);
        };
        let body = request_body(request);
        tokio::time::timeout(self.chain_budget, self.walk_chain(key, &body))
            .await
            .unwrap_or(Err(ModelError::TimedOut))
    }
}
