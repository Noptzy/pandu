#[path = "common/app_state.rs"]
mod app_state;
#[path = "common/fixture.rs"]
mod fixture;

use fixture::fixture;
use pandu_presentation::{AppState, build_router};

fn assert_shareable<T: Clone + Send + Sync + 'static>() {}

fn state(expose_docs: bool) -> AppState {
    app_state::app_state(expose_docs)
}

#[test]
fn app_state_can_be_shared_across_tasks() {
    assert_shareable::<AppState>();
}

#[test]
fn app_state_clones_independently() {
    let first = state(false);
    let copy = first.clone();

    let _first = build_router(first);
    let _second = build_router(copy);
}

#[test]
fn app_state_keeps_the_docs_flag_it_was_given() {
    assert!(state(true).expose_docs);
    assert!(!state(false).expose_docs);
}

#[tokio::test]
async fn clones_share_the_same_built_map_documents() {
    let (server, (_, _, points, _)) = fixture(false);

    server.get("/api/map/points").await.assert_status_ok();
    server.get("/api/map/points").await.assert_status_ok();

    assert_eq!(points.list_calls(), 1);
}

#[tokio::test]
async fn a_state_over_empty_stores_serves_lists_and_says_503_for_the_static_map_documents() {
    let server = axum_test::TestServer::new(build_router(state(false)));

    server.get("/api/health").await.assert_status_ok();
    server
        .get("/api/map/points")
        .await
        .assert_status(axum::http::StatusCode::SERVICE_UNAVAILABLE);
    server
        .get("/api/map/areas")
        .await
        .assert_status(axum::http::StatusCode::SERVICE_UNAVAILABLE);
    server
        .get("/api/areas?profile=coffee")
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn the_state_carries_a_recovery_catalog_that_serves_forgot_and_reset() {
    let server = axum_test::TestServer::new(build_router(state(false)));

    let forgot = server
        .post("/api/auth/forgot-password")
        .add_header("origin", "http://localhost:5180")
        .json(&serde_json::json!({"email": "siapa@warung.id"}))
        .await;
    let reset = server
        .post("/api/auth/reset-password")
        .add_header("origin", "http://localhost:5180")
        .json(&serde_json::json!({"token": "x", "password": "kata-sandi-panjang"}))
        .await;

    forgot.assert_status(axum::http::StatusCode::ACCEPTED);
    reset.assert_status(axum::http::StatusCode::UNPROCESSABLE_ENTITY);
}
