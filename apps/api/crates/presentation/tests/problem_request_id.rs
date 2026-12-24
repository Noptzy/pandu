#[path = "common/fixture.rs"]
mod fixture;

use axum::{
    Router,
    http::{HeaderName, HeaderValue},
    middleware::from_fn,
    routing::get,
};
use axum_test::TestServer;
use fixture::fixture;
use pandu_presentation::problem::request_id;
use serde_json::Value;

const REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

fn echo_server() -> TestServer {
    let router = Router::new()
        .route(
            "/echo",
            get(|| async { request_id::current().unwrap_or_else(|| "kosong".to_owned()) }),
        )
        .layer(from_fn(request_id::scope));
    TestServer::new(router)
}

#[test]
fn outside_any_request_there_is_no_current_id() {
    assert_eq!(request_id::current(), None);
}

#[tokio::test]
async fn the_scope_exposes_the_id_header_to_the_handler() {
    let response = echo_server()
        .get("/echo")
        .add_header(REQUEST_ID, HeaderValue::from_static("abc-123"))
        .await;

    assert_eq!(response.text(), "abc-123");
}

#[tokio::test]
async fn without_the_header_the_handler_sees_no_id() {
    assert_eq!(echo_server().get("/echo").await.text(), "kosong");
}

#[tokio::test]
async fn a_header_that_is_not_text_counts_as_no_id() {
    let response = echo_server()
        .get("/echo")
        .add_header(REQUEST_ID, HeaderValue::from_bytes(&[0xE9]).unwrap())
        .await;

    assert_eq!(response.text(), "kosong");
}

#[tokio::test]
async fn concurrent_requests_never_see_each_others_ids() {
    let server = echo_server();
    let ids: Vec<String> = (0..8).map(|number| format!("id-{number}")).collect();

    let responses = tokio::join!(
        server
            .get("/echo")
            .add_header(REQUEST_ID, HeaderValue::from_str(&ids[0]).unwrap()),
        server
            .get("/echo")
            .add_header(REQUEST_ID, HeaderValue::from_str(&ids[1]).unwrap()),
        server
            .get("/echo")
            .add_header(REQUEST_ID, HeaderValue::from_str(&ids[2]).unwrap()),
        server
            .get("/echo")
            .add_header(REQUEST_ID, HeaderValue::from_str(&ids[3]).unwrap()),
    );

    assert_eq!(responses.0.text(), "id-0");
    assert_eq!(responses.1.text(), "id-1");
    assert_eq!(responses.2.text(), "id-2");
    assert_eq!(responses.3.text(), "id-3");
}

#[tokio::test]
async fn a_problem_body_repeats_the_generated_request_id_header() {
    let response = fixture(true).0.get("/api/areas?profile=tea").await;

    let header = response.header(REQUEST_ID);
    let body = response.json::<Value>();
    assert_eq!(body["requestId"], header.to_str().unwrap());
    assert_eq!(header.len(), 36);
}

#[tokio::test]
async fn a_problem_body_repeats_the_caller_supplied_request_id() {
    let response = fixture(true)
        .0
        .get("/api/areas/99?profile=coffee")
        .add_header(REQUEST_ID, HeaderValue::from_static("dari-klien-42"))
        .await;

    assert_eq!(response.json::<Value>()["requestId"], "dari-klien-42");
    assert_eq!(response.header(REQUEST_ID), "dari-klien-42");
}

#[tokio::test]
async fn every_problem_status_carries_the_request_id() {
    let (server, (areas, ..)) = fixture(true);
    areas.fail_next_with(pandu_domain::StorageError::Unavailable);

    for (path, status) in [
        ("/api/areas?profile=tea", 422),
        ("/api/nowhere", 404),
        ("/api/areas?profile=coffee", 503),
    ] {
        let response = server.get(path).await;
        assert_eq!(response.status_code().as_u16(), status, "{path}");
        assert!(response.json::<Value>()["requestId"].is_string(), "{path}");
    }
}

#[tokio::test]
async fn the_id_can_be_carried_into_a_separate_task() {
    let router = Router::new()
        .route(
            "/task",
            get(|| async {
                let task = request_id::carried(async { request_id::current() });
                tokio::spawn(task).await.unwrap().unwrap_or_default()
            }),
        )
        .layer(from_fn(request_id::scope));

    let response = TestServer::new(router)
        .get("/task")
        .add_header(REQUEST_ID, HeaderValue::from_static("abc-123"))
        .await;

    assert_eq!(response.text(), "abc-123");
    assert_eq!(
        request_id::carried(async { request_id::current() }).await,
        None
    );
}
