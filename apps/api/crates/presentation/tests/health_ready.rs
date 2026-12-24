use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::http::StatusCode;
use axum_test::TestServer;
use pandu_application::{ReadinessProbe, ServiceFuture};
use pandu_domain::StorageError;
use pandu_presentation::{AppState, build_router};
use pandu_testkit::FakeServices;
use serde_json::{Value, json};

#[derive(Clone)]
enum Answer {
    Ready,
    Failing(StorageError),
    Silent,
}

struct Probe {
    answer: Answer,
    calls: Arc<AtomicUsize>,
}

impl ReadinessProbe for Probe {
    fn ready(&self) -> ServiceFuture<'_, (), StorageError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            match &self.answer {
                Answer::Ready => Ok(()),
                Answer::Failing(error) => Err(error.clone()),
                Answer::Silent => std::future::pending().await,
            }
        })
    }
}

fn server(answer: Answer) -> (TestServer, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let probe = Probe {
        answer,
        calls: Arc::clone(&calls),
    };
    let services = FakeServices::default();
    let state = AppState::new(services.settings(), services.use_cases(), Arc::new(probe));
    (TestServer::new(build_router(state)), calls)
}

fn assert_not_ready(response: &axum_test::TestResponse) {
    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    response.assert_header("content-type", "application/problem+json");
    response.assert_header("cache-control", "no-store");
    let body = response.json::<Value>();
    assert_eq!(body["code"], "UNAVAILABLE");
    assert!(body["requestId"].is_string());
}

#[tokio::test]
async fn answers_ready_when_every_dependency_answers() {
    let (server, calls) = server(Answer::Ready);

    let response = server.get("/api/readyz").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/json");
    response.assert_header("cache-control", "no-store");
    assert_eq!(response.json::<Value>(), json!({ "status": "ready" }));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn every_call_asks_again() {
    let (server, calls) = server(Answer::Ready);

    server.get("/api/readyz").await;
    server.get("/api/readyz").await;

    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn a_failing_dependency_is_a_503_problem_without_internal_text() {
    for error in [
        StorageError::Unavailable,
        StorageError::Corrupt("postgres://rahasia@db".to_owned()),
    ] {
        let (server, _) = server(Answer::Failing(error));

        let response = server.get("/api/readyz").await;

        assert_not_ready(&response);
        assert!(!response.text().contains("rahasia"));
    }
}

#[tokio::test(start_paused = true)]
async fn a_dependency_that_never_answers_is_a_503_problem() {
    let (server, _) = server(Answer::Silent);
    let started = tokio::time::Instant::now();

    let response = server.get("/api/readyz").await;

    assert_not_ready(&response);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[tokio::test]
async fn liveness_stays_up_while_readiness_is_down() {
    let (server, calls) = server(Answer::Failing(StorageError::Unavailable));

    server.get("/api/health").await.assert_status_ok();

    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let (server, calls) = server(Answer::Ready);

    server
        .post("/api/readyz")
        .add_header("origin", "http://localhost:5180")
        .content_type("application/json")
        .await
        .assert_status(StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
