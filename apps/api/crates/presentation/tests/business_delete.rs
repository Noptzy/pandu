use axum::http::StatusCode;
use pandu_testkit::auth_server::{
    AuthFixture, ORIGIN, OTHER_EMAIL, OWNER_EMAIL, PASSWORD, auth_fixture, other_cookie,
    owner_cookie,
};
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
async fn the_right_name_deletes_everything_and_answers_204_with_a_cleared_cookie() {
    let fixture = auth_fixture();

    let response = delete_as_owner(&fixture, "Kopi Senja").await;

    response.assert_status(StatusCode::NO_CONTENT);
    assert_eq!(response.text(), "");
    let cleared = response.header("set-cookie").to_str().unwrap().to_owned();
    assert!(cleared.starts_with("pandu_session=;") && cleared.contains("Max-Age=0"));
    assert!(cleared.contains("HttpOnly"));
    assert_eq!(fixture.ports.users.accounts().len(), 1);
}

#[tokio::test]
async fn afterwards_the_old_session_is_dead_and_the_account_cannot_sign_in() {
    let fixture = auth_fixture();
    delete_as_owner(&fixture, "Kopi Senja").await;

    for path in ["/api/auth/me", "/api/business"] {
        fixture
            .server
            .get(path)
            .add_header("cookie", owner_cookie())
            .await
            .assert_status(StatusCode::UNAUTHORIZED);
    }
    fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": OWNER_EMAIL, "password": PASSWORD}))
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_other_owner_keeps_the_account_the_business_and_the_session() {
    let fixture = auth_fixture();
    delete_as_owner(&fixture, "Kopi Senja").await;

    let business = fixture
        .server
        .get("/api/business")
        .add_header("cookie", other_cookie())
        .await;

    business.assert_status_ok();
    assert_eq!(business.json::<Value>()["data"]["name"], "Warung Budi");
    fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": OTHER_EMAIL, "password": PASSWORD}))
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn deleting_twice_the_second_call_is_a_plain_401() {
    let fixture = auth_fixture();
    delete_as_owner(&fixture, "Kopi Senja").await;

    let again = delete_as_owner(&fixture, "Kopi Senja").await;

    again.assert_status(StatusCode::UNAUTHORIZED);
    again.assert_header("content-type", "application/problem+json");
}
