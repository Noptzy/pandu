use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION, header::USER_AGENT},
    response::{IntoResponse, Response},
    routing::post,
};
use serde_json::Value;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiBehavior {
    Accept,
    Status(u16),
    BrokenJson,
    Slow(Duration),
    Redirect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordedRequest {
    pub authorization: Option<String>,
    pub user_agent: Option<String>,
    pub body: Value,
}

#[derive(Clone)]
struct ApiState {
    behavior: ApiBehavior,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
}

pub struct FakeEmailApi {
    address: SocketAddr,
    requests: Arc<Mutex<Vec<RecordedRequest>>>,
    task: JoinHandle<()>,
}

pub const LEAKY_BODY: &str = r#"{"error":"rahasia-internal-layanan"}"#;

impl FakeEmailApi {
    pub async fn start(behavior: ApiBehavior) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
        let address = listener.local_addr().expect("a local address");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let state = ApiState {
            behavior,
            requests: Arc::clone(&requests),
        };
        let router = Router::new()
            .route("/emails", post(receive))
            .with_state(state);
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        Self {
            address,
            requests,
            task,
        }
    }

    #[must_use]
    pub fn url(&self) -> String {
        format!("http://{}/emails", self.address)
    }

    #[must_use]
    pub fn requests(&self) -> Vec<RecordedRequest> {
        self.requests.lock().expect("requests lock").clone()
    }
}

impl Drop for FakeEmailApi {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn receive(State(state): State<ApiState>, headers: HeaderMap, body: Bytes) -> Response {
    state
        .requests
        .lock()
        .expect("requests lock")
        .push(RecordedRequest {
            authorization: headers
                .get(AUTHORIZATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
            user_agent: headers
                .get(USER_AGENT)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
            body: serde_json::from_slice(&body).unwrap_or(Value::Null),
        });
    match state.behavior {
        ApiBehavior::Accept => (StatusCode::OK, r#"{"id":"email-1"}"#).into_response(),
        ApiBehavior::Status(code) => (
            StatusCode::from_u16(code).expect("a valid status"),
            LEAKY_BODY,
        )
            .into_response(),
        ApiBehavior::BrokenJson => (StatusCode::OK, "{tidak lengkap").into_response(),
        ApiBehavior::Slow(delay) => {
            tokio::time::sleep(delay).await;
            (StatusCode::OK, r#"{"id":"email-1"}"#).into_response()
        }
        ApiBehavior::Redirect => (
            StatusCode::TEMPORARY_REDIRECT,
            [("location", "http://127.0.0.1:1/dialihkan")],
        )
            .into_response(),
    }
}
