#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use axum_test::TestServer;
use fixture::fixture;

fn server() -> TestServer {
    fixture(true).0
}

fn server_without_docs() -> TestServer {
    fixture(false).0
}

#[tokio::test]
async fn unknown_route_under_api_returns_404() {
    server()
        .get("/api/does-not-exist")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_route_at_root_returns_404() {
    server()
        .get("/does-not-exist")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn root_and_bare_api_prefix_return_404() {
    let server = server();

    server.get("/").await.assert_status(StatusCode::NOT_FOUND);
    server
        .get("/api")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn deeply_nested_unknown_route_returns_404() {
    server()
        .get("/api/health/extra/segments/that/do/not/exist")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn docs_ui_is_served_as_html() {
    let response = server().get("/api/docs").await;

    response.assert_status_ok();
    assert!(
        response
            .header("content-type")
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert!(response.text().contains("PANDU API"));
}

#[tokio::test]
async fn docs_ui_is_hidden_when_docs_are_not_exposed() {
    server_without_docs()
        .get("/api/docs")
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn health_stays_available_when_docs_are_not_exposed() {
    server_without_docs()
        .get("/api/health")
        .await
        .assert_status_ok();
}
