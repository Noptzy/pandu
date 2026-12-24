#[path = "common/app_state.rs"]
mod app_state;

use axum::{
    Router,
    http::StatusCode,
    middleware::from_fn_with_state,
    routing::{any, get},
};
use axum_test::TestServer;
use pandu_presentation::middleware::mutation_guard;
use serde_json::Value;

const ORIGIN: &str = "http://localhost:5180";

fn server() -> TestServer {
    let state = app_state::app_state(false);
    TestServer::new(
        Router::new()
            .route("/", any(|| async { "dilewati" }))
            .route("/baca", get(|| async { "dibaca" }))
            .layer(from_fn_with_state(state, mutation_guard)),
    )
}

#[tokio::test]
async fn reading_needs_no_origin_and_no_content_type() {
    let server = server();

    server.get("/baca").await.assert_status_ok();
    server
        .method(axum::http::Method::HEAD, "/baca")
        .await
        .assert_status_ok();
    server
        .method(axum::http::Method::OPTIONS, "/")
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn every_changing_method_needs_the_exact_origin() {
    for method in ["POST", "PUT", "PATCH", "DELETE"] {
        let method = axum::http::Method::from_bytes(method.as_bytes()).unwrap();
        let ok = server()
            .method(method.clone(), "/")
            .add_header("origin", ORIGIN)
            .content_type("application/json")
            .await;
        ok.assert_status_ok();

        for origin in [
            None,
            Some("null"),
            Some("https://localhost:5180"),
            Some("http://localhost:5181"),
            Some("http://localhost:5180/"),
            Some("http://localhost:5180.jahat.example"),
            Some("http://jahat.example"),
            Some("HTTP://LOCALHOST:5180"),
            Some(""),
            Some(" http://localhost:5180"),
        ] {
            let mut request = server()
                .method(method.clone(), "/")
                .content_type("application/json");
            if let Some(origin) = origin {
                request = request.add_header("origin", origin);
            }

            let response = request.await;

            response.assert_status(StatusCode::FORBIDDEN);
            response.assert_header("content-type", "application/problem+json");
            assert_eq!(
                response.json::<Value>()["code"],
                "FORBIDDEN",
                "{method} {origin:?}"
            );
        }
    }
}

#[tokio::test]
async fn a_changing_request_must_declare_json() {
    for (media, accepted) in [
        (Some("application/json"), true),
        (Some("application/json; charset=utf-8"), true),
        (Some("APPLICATION/JSON"), true),
        (Some(" application/json "), true),
        (Some("application/jsonx"), false),
        (Some("application/problem+json"), false),
        (Some("application/json-patch+json"), false),
        (Some("text/plain"), false),
        (Some("application/x-www-form-urlencoded"), false),
        (Some("multipart/form-data; boundary=x"), false),
        (Some(""), false),
        (None, false),
    ] {
        let mut request = server().post("/").add_header("origin", ORIGIN);
        if let Some(media) = media {
            request = request.content_type(media);
        }

        let response = request.await;

        if accepted {
            response.assert_status_ok();
        } else {
            response.assert_status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
            response.assert_header("content-type", "application/problem+json");
        }
    }
}

#[tokio::test]
async fn the_origin_is_checked_before_the_content_type() {
    let response = server().post("/").content_type("text/plain").await;

    response.assert_status(StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_refused_request_never_reaches_the_handler() {
    let server = server();

    let refused = server
        .post("/")
        .add_header("origin", "http://jahat.example")
        .await;

    assert_ne!(refused.text(), "dilewati");
}
