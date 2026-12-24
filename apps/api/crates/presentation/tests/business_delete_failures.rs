use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_domain::business::BusinessWriteError;
use pandu_testkit::auth_server::{AuthFixture, ORIGIN, auth_fixture, owner_cookie};
use serde_json::{Value, json};

async fn delete(
    fixture: &AuthFixture,
    cookie: Option<String>,
    body: &Value,
) -> axum_test::TestResponse {
    let mut request = fixture
        .server
        .delete("/api/business")
        .add_header("origin", ORIGIN);
    if let Some(cookie) = cookie {
        request = request.add_header("cookie", cookie);
    }
    request.json(body).await
}

async fn delete_as_owner(fixture: &AuthFixture, typed: &str) -> axum_test::TestResponse {
    delete(
        fixture,
        Some(owner_cookie()),
        &json!({ "confirmName": typed }),
    )
    .await
}

#[tokio::test]
async fn a_failing_delete_is_a_generic_503_and_keeps_everything() {
    let fixture = auth_fixture();
    fixture
        .ports
        .users
        .fail_next_delete_with(BusinessWriteError::Storage(StorageError::Unavailable));

    let response = delete_as_owner(&fixture, "Kopi Senja").await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert!(response.maybe_header("retry-after").is_some());
    assert_eq!(fixture.ports.users.accounts().len(), 2);
    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn a_business_that_vanished_in_between_is_a_404() {
    let fixture = auth_fixture();
    fixture
        .ports
        .users
        .fail_next_delete_with(BusinessWriteError::Missing);

    let response = delete_as_owner(&fixture, "Kopi Senja").await;

    response.assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_response_is_never_cached() {
    let fixture = auth_fixture();

    let response = delete_as_owner(&fixture, "Kopi Senja").await;

    response.assert_header("cache-control", "no-store");
}
