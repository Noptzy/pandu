#[path = "common/fixture.rs"]
mod fixture;

use axum::{
    Router,
    http::{HeaderName, HeaderValue, StatusCode},
    routing::get,
};
use axum_test::TestServer;
use fixture::fixture;
use pandu_presentation::layers;
use pandu_presentation::middleware::MAX_IN_FLIGHT;
use serde_json::Value;

const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

fn server() -> TestServer {
    fixture(true).0
}

#[tokio::test]
async fn response_carries_a_generated_request_id() {
    let response = server().get("/api/health").await;

    let request_id = response.header(REQUEST_ID);
    assert_eq!(request_id.to_str().unwrap().len(), 36);
}

#[tokio::test]
async fn each_request_gets_a_distinct_request_id() {
    let server = server();

    let first = server.get("/api/health").await.header(REQUEST_ID);
    let second = server.get("/api/health").await.header(REQUEST_ID);

    assert_ne!(first, second);
}

#[tokio::test]
async fn request_id_is_present_on_404_responses() {
    let response = server().get("/api/nope").await;

    assert!(response.maybe_header(REQUEST_ID).is_some());
}

#[tokio::test]
async fn caller_supplied_request_id_is_kept() {
    let response = server()
        .get("/api/health")
        .add_header(REQUEST_ID, HeaderValue::from_static("abc-123"))
        .await;

    assert_eq!(response.header(REQUEST_ID), "abc-123");
}

#[tokio::test]
async fn gzip_is_applied_when_the_client_asks_for_it() {
    let response = server()
        .get("/api/docs")
        .add_header("accept-encoding", "gzip")
        .await;

    response.assert_status_ok();
    assert_eq!(response.header("content-encoding"), "gzip");
}

fn stalled_and_panicking() -> TestServer {
    let router = Router::new()
        .route("/stalled", get(std::future::pending::<&'static str>))
        .route("/panics", get(|| async { boom() }))
        .route("/fine", get(|| async { "baik" }));
    TestServer::new(layers::apply(router, MAX_IN_FLIGHT))
}

fn boom() -> &'static str {
    panic!("rahasia internal: kata sandi db=hunter2")
}

#[tokio::test(start_paused = true)]
async fn a_handler_that_never_answers_becomes_a_503_problem_with_retry_after() {
    let response = stalled_and_panicking().get("/stalled").await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    response.assert_header("content-type", "application/problem+json");
    assert!(
        response
            .header("retry-after")
            .to_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            >= 1
    );
    let body = response.json::<Value>();
    assert_eq!(body["code"], "UNAVAILABLE");
    assert_eq!(body["status"], 503);
    assert_ne!(body["detail"].as_str().unwrap(), "");
    assert_eq!(
        body["requestId"],
        response.header(REQUEST_ID).to_str().unwrap()
    );
}

#[tokio::test(start_paused = true)]
async fn a_timeout_is_never_a_408_and_never_has_an_empty_body() {
    let response = stalled_and_panicking().get("/stalled").await;

    assert_ne!(response.status_code(), StatusCode::REQUEST_TIMEOUT);
    assert!(!response.as_bytes().is_empty());
    assert_eq!(response.header("cache-control"), "no-store");
}

#[tokio::test]
async fn a_panicking_handler_becomes_a_generic_500_problem() {
    let response = stalled_and_panicking().get("/panics").await;

    response.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    response.assert_header("content-type", "application/problem+json");
    let body = response.json::<Value>();
    assert_eq!(body["code"], "INTERNAL_ERROR");
    assert_eq!(
        body["requestId"],
        response.header(REQUEST_ID).to_str().unwrap()
    );
    assert!(!response.text().contains("hunter2"));
    assert!(!response.text().contains("rahasia"));
}

#[tokio::test]
async fn the_server_keeps_answering_after_a_panic() {
    let server = stalled_and_panicking();

    server.get("/panics").await;
    server.get("/panics").await;

    server.get("/fine").await.assert_text("baik");
}

#[tokio::test]
async fn an_unusable_caller_supplied_request_id_is_replaced_by_a_fresh_one() {
    let server = server();
    let giant = "x".repeat(10_000);

    for id in [giant.as_str(), "ada spasi", "<script>alert(1)</script>"] {
        let response = server
            .get("/api/health")
            .add_header(REQUEST_ID, HeaderValue::from_str(id).unwrap())
            .await;

        let request_id = response.header(REQUEST_ID);
        assert_eq!(request_id.to_str().unwrap().len(), 36, "{id:.20}");
        assert_ne!(request_id.to_str().unwrap(), id);
    }
}
