use axum::http::StatusCode;
use pandu_application::auth::mail::PASSWORD_CHANGED_SUBJECT;
use pandu_testkit::auth_server::{
    AuthFixture, ORIGIN, OWNER_EMAIL, PASSWORD, auth_fixture, other_cookie, owner_cookie,
};
use pandu_testkit::recovery_world::{NEW_PASSWORD, token_in};
use serde_json::json;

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
async fn a_good_token_sets_the_new_password_and_the_old_one_stops_working() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;

    let response = reset(&fixture, &token, NEW_PASSWORD).await;

    response.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(response.text(), "");
    assert_eq!(login(&fixture, PASSWORD).await, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&fixture, NEW_PASSWORD).await, StatusCode::OK);
}

#[tokio::test]
async fn every_earlier_session_of_that_user_is_dead_but_other_users_stay_signed_in() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;

    reset(&fixture, &token, NEW_PASSWORD)
        .await
        .assert_status(StatusCode::NO_CONTENT);

    for path in ["/api/auth/me", "/api/business"] {
        fixture
            .server
            .get(path)
            .add_header("cookie", owner_cookie())
            .await
            .assert_status(StatusCode::UNAUTHORIZED);
        fixture
            .server
            .get(path)
            .add_header("cookie", other_cookie())
            .await
            .assert_status_ok();
    }
}

#[tokio::test]
async fn a_password_changed_email_follows_without_any_secret_in_it() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;

    reset(&fixture, &token, NEW_PASSWORD).await;
    let sent = fixture.recovery.deliver_pending().await;

    assert_eq!(sent[1].subject, PASSWORD_CHANGED_SUBJECT);
    assert_eq!(sent[1].to.as_str(), OWNER_EMAIL);
    assert!(!sent[1].text.contains(&token));
    assert!(!sent[1].text.contains(NEW_PASSWORD));
    assert!(!sent[1].html.contains(NEW_PASSWORD));
}

#[tokio::test]
async fn a_failing_notice_does_not_undo_the_reset() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;
    fixture
        .recovery
        .mailer
        .fail_next_with(pandu_domain::ports::EmailError::TimedOut);

    reset(&fixture, &token, NEW_PASSWORD)
        .await
        .assert_status(StatusCode::NO_CONTENT);
    fixture.recovery.deliver_pending().await;

    assert_eq!(login(&fixture, NEW_PASSWORD).await, StatusCode::OK);
}

#[tokio::test]
async fn a_cleared_lock_lets_the_new_password_in_straight_away() {
    let fixture = auth_fixture();
    let token = issue_token(&fixture, OWNER_EMAIL, 1).await;
    for _ in 0..5 {
        assert_eq!(
            login(&fixture, "salah-salah-salah").await,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        login(&fixture, PASSWORD).await,
        StatusCode::TOO_MANY_REQUESTS
    );

    reset(&fixture, &token, NEW_PASSWORD)
        .await
        .assert_status(StatusCode::NO_CONTENT);

    assert_eq!(login(&fixture, NEW_PASSWORD).await, StatusCode::OK);
}
