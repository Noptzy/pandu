use axum::http::StatusCode;
use chrono::TimeDelta;
use pandu_testkit::FakeTokenGenerator;
use pandu_testkit::auth_server::{AuthFixture, ORIGIN, OWNER_EMAIL, PASSWORD, auth_fixture};
use pandu_testkit::recovery_world::{NEW_PASSWORD, token_in};
use serde_json::{Value, json};

async fn issue_token(fixture: &AuthFixture, email: &str, nth: usize) -> String {
    fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .json(&json!({ "email": email }))
        .await
        .assert_status(StatusCode::ACCEPTED);
    let sent = fixture.recovery.deliver_pending().await;
    token_in(&sent[nth - 1]).expose().to_owned()
}

async fn reset(fixture: &AuthFixture, token: &str, password: &str) -> axum_test::TestResponse {
    fixture
        .server
        .post("/api/auth/reset-password")
        .add_header("origin", ORIGIN)
        .json(&json!({ "token": token, "password": password }))
        .await
}

async fn login(fixture: &AuthFixture, password: &str) -> StatusCode {
    fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({ "email": OWNER_EMAIL, "password": password }))
        .await
        .status_code()
}

#[tokio::test]
async fn the_second_use_of_a_token_is_the_same_422_as_an_unknown_one() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;
    reset(&fixture, &token, NEW_PASSWORD).await;

    let reused = reset(&fixture, &token, "sandi-lain-yang-baru").await;
    let unknown = reset(
        &fixture,
        FakeTokenGenerator::reset(99).expose(),
        NEW_PASSWORD,
    )
    .await;

    for response in [&reused, &unknown] {
        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        response.assert_header("content-type", "application/problem+json");
        let json = response.json::<Value>();
        assert_eq!(json["code"], "VALIDATION_FAILED");
        assert_eq!(json["errors"][0]["location"], "body.token");
        assert_eq!(json["errors"][0]["code"], "RESET_TOKEN_INVALID");
    }
    assert_eq!(
        reused.json::<Value>()["detail"],
        unknown.json::<Value>()["detail"]
    );
    assert_eq!(login(&fixture, NEW_PASSWORD).await, StatusCode::OK);
}

#[tokio::test]
async fn an_expired_token_is_refused_exactly_at_thirty_minutes() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;
    fixture.ports.clock.advance(TimeDelta::minutes(30));

    let response = reset(&fixture, &token, NEW_PASSWORD).await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json::<Value>()["errors"][0]["code"],
        "RESET_TOKEN_INVALID"
    );
    assert_eq!(login(&fixture, PASSWORD).await, StatusCode::OK);
}

#[tokio::test]
async fn a_token_still_works_one_second_before_it_expires() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;
    fixture
        .ports
        .clock
        .advance(TimeDelta::minutes(30) - TimeDelta::seconds(1));

    reset(&fixture, &token, NEW_PASSWORD)
        .await
        .assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn a_token_cancelled_by_a_newer_request_is_refused_and_the_newer_one_works() {
    let fixture = auth_fixture();
    let first = issue_token(&fixture, OWNER_EMAIL, 1).await;
    let second = issue_token(&fixture, OWNER_EMAIL, 2).await;

    let old = reset(&fixture, &first, NEW_PASSWORD).await;
    let new = reset(&fixture, &second, NEW_PASSWORD).await;

    old.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    new.assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn one_users_token_never_changes_another_users_password() {
    let fixture = auth_fixture();
    let owners_token = issue_token(&fixture, OWNER_EMAIL, 1).await;

    reset(&fixture, &owners_token, NEW_PASSWORD).await;

    let other = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": "budi@warung.id", "password": PASSWORD}))
        .await;
    other.assert_status_ok();
}
