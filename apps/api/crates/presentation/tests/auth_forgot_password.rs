use axum::http::StatusCode;
use pandu_testkit::PUBLIC_ORIGIN;
use pandu_testkit::auth_server::{AuthFixture, ORIGIN, OWNER_EMAIL, auth_fixture, owner_cookie};
use pandu_testkit::recovery_world::token_in;
use serde_json::{Value, json};

async fn forgot(fixture: &AuthFixture, email: &str) -> axum_test::TestResponse {
    fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .json(&json!({ "email": email }))
        .await
}

#[tokio::test]
async fn a_registered_email_gets_a_202_and_a_link_by_email() {
    let fixture = auth_fixture();

    let response = forgot(&fixture, OWNER_EMAIL).await;

    response.assert_status(StatusCode::ACCEPTED);
    assert_eq!(
        response.json::<Value>(),
        json!({"data": {"accepted": true}})
    );
    let sent = fixture.recovery.deliver_pending().await;
    assert_eq!(sent[0].to.as_str(), OWNER_EMAIL);
    assert!(
        sent[0]
            .text
            .contains(&format!("{PUBLIC_ORIGIN}/atur-ulang-kata-sandi#token="))
    );
}

#[tokio::test]
async fn an_unknown_email_gets_exactly_the_same_answer_and_no_email() {
    let fixture = auth_fixture();

    let known = forgot(&fixture, OWNER_EMAIL).await;
    let unknown = forgot(&fixture, "tidak.ada@warung.id").await;
    fixture.recovery.deliver_pending().await;

    assert_eq!(known.status_code(), unknown.status_code());
    assert_eq!(known.text(), unknown.text());
    assert_eq!(known.header("content-type"), unknown.header("content-type"));
    assert_eq!(
        known.header("cache-control"),
        unknown.header("cache-control")
    );
    assert_eq!(fixture.recovery.mailer.attempts(), 1);
}

#[tokio::test]
async fn the_answer_never_contains_the_token_or_the_email() {
    let fixture = auth_fixture();

    let response = forgot(&fixture, OWNER_EMAIL).await;
    let sent = fixture.recovery.deliver_pending().await;

    let token = token_in(&sent[0]);
    assert!(!response.text().contains(token.expose()));
    assert!(!response.text().contains(OWNER_EMAIL));
    assert!(response.maybe_header("set-cookie").is_none());
    response.assert_header("cache-control", "no-store");
}

#[tokio::test]
async fn a_failing_email_service_still_answers_202() {
    let fixture = auth_fixture();
    fixture
        .recovery
        .mailer
        .fail_always_with(pandu_domain::ports::EmailError::Unreachable);

    let response = forgot(&fixture, OWNER_EMAIL).await;

    response.assert_status(StatusCode::ACCEPTED);
    assert_eq!(
        response.json::<Value>(),
        json!({"data": {"accepted": true}})
    );
    fixture.recovery.deliver_pending().await;
    assert_eq!(fixture.recovery.mailer.sent().len(), 0);
}

#[tokio::test]
async fn a_failing_database_behind_the_scenes_still_answers_202() {
    let fixture = auth_fixture();
    fixture
        .recovery
        .resets
        .fail_next_with(pandu_domain::StorageError::Unavailable);

    let response = forgot(&fixture, OWNER_EMAIL).await;
    fixture.recovery.deliver_pending().await;

    response.assert_status(StatusCode::ACCEPTED);
    assert_eq!(fixture.recovery.mailer.attempts(), 0);
}

#[tokio::test]
async fn asking_again_sends_a_new_link_and_cancels_the_first() {
    let fixture = auth_fixture();

    forgot(&fixture, OWNER_EMAIL).await;
    let first = fixture.recovery.deliver_pending().await;
    forgot(&fixture, OWNER_EMAIL).await;
    let both = fixture.recovery.deliver_pending().await;

    assert_ne!(token_in(&first[0]), token_in(&both[1]));
    assert_eq!(
        fixture.recovery.resets.pending_for(fixture.owner.user.id()),
        1
    );
}

#[tokio::test]
async fn it_is_public_so_a_session_cookie_changes_nothing() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&json!({ "email": OWNER_EMAIL }))
        .await;

    response.assert_status(StatusCode::ACCEPTED);
}

#[tokio::test]
async fn the_email_limit_stays_a_202_for_the_sixth_request_but_sends_nothing_more() {
    let fixture = auth_fixture();

    for _ in 0..6 {
        let response = forgot(&fixture, OWNER_EMAIL).await;
        response.assert_status(StatusCode::ACCEPTED);
    }
    fixture.recovery.deliver_pending().await;

    assert_eq!(fixture.recovery.mailer.sent().len(), 5);
}

#[tokio::test]
async fn the_ip_limit_is_a_429_with_retry_after() {
    let fixture = auth_fixture();
    for index in 0..10 {
        forgot(&fixture, &format!("orang{index}@warung.id"))
            .await
            .assert_status(StatusCode::ACCEPTED);
    }

    let response = forgot(&fixture, OWNER_EMAIL).await;

    response.assert_status(StatusCode::TOO_MANY_REQUESTS);
    response.assert_header("content-type", "application/problem+json");
    assert!(response.maybe_header("retry-after").is_some());
    assert_eq!(response.json::<Value>()["code"], "TOO_MANY_REQUESTS");
}

#[tokio::test]
async fn a_cache_outage_fails_closed_with_a_503() {
    let fixture = auth_fixture();
    fixture
        .ports
        .limiter
        .fail_with(pandu_domain::StorageError::Unavailable);

    let response = forgot(&fixture, OWNER_EMAIL).await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(fixture.recovery.mailer.attempts(), 0);
}
