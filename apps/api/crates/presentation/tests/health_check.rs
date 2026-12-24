#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use axum_test::TestServer;
use fixture::fixture;
use pandu_domain::StorageError;
use serde_json::{Value, json};

fn server() -> TestServer {
    fixture(true).0
}

#[tokio::test]
async fn health_returns_ok_status_as_json() {
    let response = server().get("/api/health").await;

    response.assert_status_ok();
    response.assert_header("content-type", "application/json");
    assert_eq!(response.json::<Value>(), json!({ "status": "ok" }));
}

#[tokio::test]
async fn health_rejects_methods_other_than_get() {
    let server = server();

    server
        .post("/api/health")
        .await
        .assert_status(StatusCode::METHOD_NOT_ALLOWED);
    server
        .delete("/api/health")
        .await
        .assert_status(StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn health_ignores_query_string() {
    let response = server().get("/api/health?probe=1&x=%FF").await;

    response.assert_status_ok();
    assert_eq!(response.json::<Value>(), json!({ "status": "ok" }));
}

#[tokio::test]
async fn health_is_not_served_outside_the_api_prefix() {
    server()
        .get("/health")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn health_path_is_case_sensitive() {
    server()
        .get("/api/Health")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn health_never_touches_the_data_stores() {
    let (server, (areas, cache, points, shapes)) = fixture(true);
    areas.fail_next_with(StorageError::Unavailable);
    points.fail_next_with(StorageError::Unavailable);

    server.get("/api/health").await.assert_status_ok();

    assert_eq!(areas.list_calls(), 0);
    assert_eq!(cache.get_calls(), 0);
    assert_eq!(points.list_calls(), 0);
    assert_eq!(shapes.list_calls(), 0);
}
