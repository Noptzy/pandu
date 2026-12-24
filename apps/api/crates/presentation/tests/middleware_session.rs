use std::sync::Arc;

use axum::{Extension, Router, http::StatusCode, middleware::from_fn, routing::get};
use axum_test::TestServer;
use chrono::TimeDelta;
use pandu_application::auth::{AuthUseCases, AuthenticatedOwner};
use pandu_domain::StorageError;
use pandu_presentation::middleware::{Sessions, require_owner};
use pandu_testkit::auth_server::{auth_fixture, expired_cookie, forged_cookie, owner_cookie};
use pandu_testkit::{FakeAuthPorts, fake_auth_ports};
use serde_json::Value;

async fn show(Extension(owner): Extension<AuthenticatedOwner>) -> String {
    owner.user_id.to_string()
}

fn server_with(ports: FakeAuthPorts) -> TestServer {
    TestServer::new(
        Router::new()
            .route("/", get(show).post(show))
            .route_layer(from_fn(require_owner))
            .layer(Extension(Sessions(Arc::new(AuthUseCases::new(ports))))),
    )
}

#[tokio::test]
async fn a_valid_session_cookie_yields_the_owner() {
    let fixture = auth_fixture();
    let server = server_with(fixture.ports.clone());

    let response = server.get("/").add_header("cookie", owner_cookie()).await;

    assert_eq!(response.text(), fixture.owner.user.id().to_string());
}

#[tokio::test]
async fn every_kind_of_bad_cookie_is_a_401_problem() {
    let fixture = auth_fixture();
    let server = server_with(fixture.ports.clone());

    for cookie in [
        None,
        Some(forged_cookie()),
        Some(expired_cookie()),
        Some("pandu_session=x".to_owned()),
    ] {
        let mut request = server.get("/");
        if let Some(cookie) = cookie {
            request = request.add_header("cookie", cookie);
        }

        let response = request.await;

        response.assert_status_unauthorized();
        response.assert_header("content-type", "application/problem+json");
        assert_eq!(response.json::<Value>()["code"], "UNAUTHORIZED");
    }
}

#[tokio::test]
async fn an_empty_world_knows_nobody() {
    let server = server_with(fake_auth_ports());

    server
        .get("/")
        .add_header("cookie", owner_cookie())
        .await
        .assert_status_unauthorized();
}

#[tokio::test]
async fn reading_leaves_the_session_as_it_is_but_changing_extends_it() {
    let fixture = auth_fixture();
    let sessions = fixture.ports.sessions.clone();
    fixture.ports.clock.advance(TimeDelta::minutes(5));
    let server = server_with(fixture.ports.clone());

    server.get("/").add_header("cookie", owner_cookie()).await;
    let after_reading = sessions.touch_lifetimes().len();
    server.post("/").add_header("cookie", owner_cookie()).await;

    assert_eq!(after_reading, 0);
    assert_eq!(sessions.touch_lifetimes().len(), 1);
}

#[tokio::test]
async fn a_later_cookie_is_tried_when_the_first_one_is_dead() {
    let fixture = auth_fixture();
    let server = server_with(fixture.ports.clone());
    let cookies = format!("{}; {}", forged_cookie(), owner_cookie());

    let response = server.get("/").add_header("cookie", cookies).await;

    assert_eq!(response.text(), fixture.owner.user.id().to_string());
}

#[tokio::test]
async fn an_unreachable_session_store_is_a_503_and_never_lets_anyone_in() {
    let fixture = auth_fixture();
    fixture.ports.sessions.fail_with(StorageError::Unavailable);
    let server = server_with(fixture.ports.clone());

    let response = server.get("/").add_header("cookie", owner_cookie()).await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE");
}
