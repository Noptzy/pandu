use axum::http::StatusCode;
use pandu_testkit::auth_server::{
    AuthFixture, ORIGIN, auth_fixture, expired_cookie, forged_cookie, malformed_cookie,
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
async fn a_wrong_name_is_422_confirm_mismatch_and_nothing_is_deleted() {
    let fixture = auth_fixture();

    for typed in [
        "kopi senja",
        "KOPI SENJA",
        "Kopi",
        "",
        "   ",
        "Warung Budi",
        "Kopi Senja!",
    ] {
        let response = delete_as_owner(&fixture, typed).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        response.assert_header("content-type", "application/problem+json");
        let json = response.json::<Value>();
        assert_eq!(json["code"], "VALIDATION_FAILED", "{typed:?}");
        assert_eq!(json["errors"][0]["code"], "CONFIRM_MISMATCH", "{typed:?}");
        assert_eq!(json["errors"][0]["location"], "body.confirmName");
    }
    assert_eq!(fixture.ports.users.accounts().len(), 2);
    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn a_missing_or_wrongly_typed_name_never_deletes_anything() {
    let fixture = auth_fixture();

    let missing = delete(&fixture, Some(owner_cookie()), &json!({})).await;
    let wrong_type = delete(&fixture, Some(owner_cookie()), &json!({"confirmName": 5})).await;

    missing.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        missing.json::<Value>()["errors"][0]["code"],
        "CONFIRM_MISMATCH"
    );
    wrong_type.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(fixture.ports.users.accounts().len(), 2);
}

#[tokio::test]
async fn spaces_around_the_typed_name_are_ignored() {
    let fixture = auth_fixture();

    let response = delete_as_owner(&fixture, "  \tKopi Senja \n").await;

    response.assert_status(StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn nobody_can_delete_without_a_valid_session() {
    let fixture = auth_fixture();
    let body = json!({"confirmName": "Kopi Senja"});

    for cookie in [
        None,
        Some(forged_cookie()),
        Some(malformed_cookie()),
        Some(expired_cookie()),
    ] {
        let response = delete(&fixture, cookie, &body).await;

        response.assert_status(StatusCode::UNAUTHORIZED);
    }
    assert_eq!(fixture.ports.users.accounts().len(), 2);
}

#[tokio::test]
async fn one_owner_cannot_delete_another_owners_business_by_typing_its_name() {
    let fixture = auth_fixture();

    let response = delete(
        &fixture,
        Some(owner_cookie()),
        &json!({"confirmName": "Warung Budi"}),
    )
    .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(fixture.ports.users.accounts().len(), 2);
}

#[tokio::test]
async fn origin_and_content_type_are_enforced() {
    let fixture = auth_fixture();

    let foreign = fixture
        .server
        .delete("/api/business")
        .add_header("origin", "https://jahat.example")
        .add_header("cookie", owner_cookie())
        .json(&json!({"confirmName": "Kopi Senja"}))
        .await;
    let missing = fixture
        .server
        .delete("/api/business")
        .add_header("cookie", owner_cookie())
        .json(&json!({"confirmName": "Kopi Senja"}))
        .await;
    let text = fixture
        .server
        .delete("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .content_type("text/plain")
        .text("Kopi Senja")
        .await;

    foreign.assert_status(StatusCode::FORBIDDEN);
    missing.assert_status(StatusCode::FORBIDDEN);
    text.assert_status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(fixture.ports.users.accounts().len(), 2);
}
