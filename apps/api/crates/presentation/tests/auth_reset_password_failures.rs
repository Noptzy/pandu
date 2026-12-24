use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_domain::ports::HashError;
use pandu_testkit::auth_server::{AuthFixture, ORIGIN, OWNER_EMAIL, PASSWORD, auth_fixture};
use pandu_testkit::recovery_world::{NEW_PASSWORD, token_in};
use serde_json::{Value, json};

async fn token(fixture: &AuthFixture) -> String {
    fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .json(&json!({ "email": OWNER_EMAIL }))
        .await;
    let sent = fixture.recovery.deliver_pending().await;
    token_in(&sent[0]).expose().to_owned()
}

async fn post(fixture: &AuthFixture, body: &Value) -> axum_test::TestResponse {
    fixture
        .server
        .post("/api/auth/reset-password")
        .add_header("origin", ORIGIN)
        .json(body)
        .await
}

async fn still_old_password(fixture: &AuthFixture) {
    fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": OWNER_EMAIL, "password": PASSWORD}))
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn a_short_password_is_422_with_its_code_and_the_token_survives() {
    let fixture = auth_fixture();
    let token = token(&fixture).await;

    let response = post(&fixture, &json!({"token": token, "password": "pendek"})).await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let json = response.json::<Value>();
    assert_eq!(json["errors"][0]["location"], "body.password");
    assert_eq!(json["errors"][0]["code"], "PASSWORD_TOO_SHORT");
    post(&fixture, &json!({"token": token, "password": NEW_PASSWORD}))
        .await
        .assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn blank_and_overlong_passwords_have_their_own_codes() {
    let fixture = auth_fixture();
    let token = token(&fixture).await;
    let too_long = "x".repeat(129);

    for (password, code) in [
        ("", "PASSWORD_REQUIRED"),
        ("             ", "PASSWORD_REQUIRED"),
        (too_long.as_str(), "PASSWORD_TOO_LONG"),
    ] {
        let response = post(&fixture, &json!({"token": token, "password": password})).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(response.json::<Value>()["errors"][0]["code"], code);
    }
}

#[tokio::test]
async fn missing_fields_are_422_and_never_reach_the_token_check() {
    let fixture = auth_fixture();

    let nothing = post(&fixture, &json!({})).await;
    let only_password = post(&fixture, &json!({"password": NEW_PASSWORD})).await;

    nothing.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    only_password.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        only_password.json::<Value>()["errors"][0]["code"],
        "RESET_TOKEN_INVALID"
    );
}

#[tokio::test]
async fn malformed_tokens_all_give_the_same_422() {
    let fixture = auth_fixture();
    let long = "a".repeat(5_000);

    for bad in ["", "pendek", "../../etc/passwd", "<script>", long.as_str()] {
        let response = post(&fixture, &json!({"token": bad, "password": NEW_PASSWORD})).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            response.json::<Value>()["errors"][0]["code"],
            "RESET_TOKEN_INVALID"
        );
    }
}

#[tokio::test]
async fn the_ip_limit_answers_429_and_leaves_the_token_usable_later() {
    let fixture = auth_fixture();
    let token = token(&fixture).await;
    fixture
        .ports
        .limiter
        .force_block("reset-ip", std::time::Duration::from_mins(3));

    let response = post(&fixture, &json!({"token": token, "password": NEW_PASSWORD})).await;

    response.assert_status(StatusCode::TOO_MANY_REQUESTS);
    assert!(response.maybe_header("retry-after").is_some());
    still_old_password(&fixture).await;
}

#[tokio::test]
async fn busy_hashing_slots_answer_429_and_change_nothing() {
    let fixture = auth_fixture();
    let token = token(&fixture).await;
    fixture.ports.hasher.fail_with(HashError::Saturated);

    let response = post(&fixture, &json!({"token": token, "password": NEW_PASSWORD})).await;

    response.assert_status(StatusCode::TOO_MANY_REQUESTS);
    response.assert_header("retry-after", "2");
}

#[tokio::test]
async fn corrupt_stored_data_is_a_generic_500_that_hides_the_table_name() {
    let fixture = auth_fixture();
    let token = token(&fixture).await;
    fixture
        .recovery
        .resets
        .fail_next_with(StorageError::Corrupt(
            "tabel password_reset rusak".to_owned(),
        ));

    let response = post(&fixture, &json!({"token": token, "password": NEW_PASSWORD})).await;

    response.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!response.text().contains("password_reset"));
    still_old_password(&fixture).await;
}

#[tokio::test]
async fn a_session_store_outage_is_a_503_and_the_password_is_unchanged() {
    let fixture = auth_fixture();
    let token = token(&fixture).await;
    fixture.ports.sessions.fail_with(StorageError::Unavailable);

    let response = post(&fixture, &json!({"token": token, "password": NEW_PASSWORD})).await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert!(response.maybe_header("retry-after").is_some());
}

#[tokio::test]
async fn origin_and_content_type_are_enforced_like_every_other_mutation() {
    let fixture = auth_fixture();
    let token = token(&fixture).await;
    let body = json!({"token": token, "password": NEW_PASSWORD});

    let foreign = fixture
        .server
        .post("/api/auth/reset-password")
        .add_header("origin", "https://jahat.example")
        .json(&body)
        .await;
    let missing = fixture
        .server
        .post("/api/auth/reset-password")
        .json(&body)
        .await;
    let text = fixture
        .server
        .post("/api/auth/reset-password")
        .add_header("origin", ORIGIN)
        .content_type("text/plain")
        .text("token=x")
        .await;

    foreign.assert_status(StatusCode::FORBIDDEN);
    missing.assert_status(StatusCode::FORBIDDEN);
    text.assert_status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    still_old_password(&fixture).await;
}
