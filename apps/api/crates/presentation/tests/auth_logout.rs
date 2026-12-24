use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_testkit::FakeTokenGenerator;
use pandu_testkit::auth_server::{
    ORIGIN, auth_fixture, expired_cookie, forged_cookie, malformed_cookie, other_cookie,
    owner_cookie,
};
use serde_json::Value;

#[tokio::test]
async fn revokes_only_the_presented_session_and_clears_the_cookie() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .post("/api/auth/logout")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .content_type("application/json")
        .await;

    response.assert_status(StatusCode::NO_CONTENT);
    let cleared = response.header("set-cookie").to_str().unwrap().to_owned();
    assert!(cleared.starts_with("pandu_session=;"));
    assert!(cleared.contains("Max-Age=0") && cleared.contains("HttpOnly"));
    assert!(
        fixture
            .ports
            .sessions
            .get(&FakeTokenGenerator::token(101))
            .is_none()
    );
    assert!(
        fixture
            .ports
            .sessions
            .get(&FakeTokenGenerator::token(102))
            .is_some()
    );
    assert_eq!(response.text(), "");
}

#[tokio::test]
async fn is_safe_to_repeat_and_works_without_a_valid_session() {
    let fixture = auth_fixture();

    for cookie in [
        Some(owner_cookie()),
        Some(owner_cookie()),
        Some(forged_cookie()),
        Some(expired_cookie()),
        Some(malformed_cookie()),
        None,
    ] {
        let mut request = fixture
            .server
            .post("/api/auth/logout")
            .add_header("origin", ORIGIN)
            .content_type("application/json");
        if let Some(cookie) = cookie {
            request = request.add_header("cookie", cookie);
        }

        let response = request.await;

        response.assert_status(StatusCode::NO_CONTENT);
        assert!(
            response
                .header("set-cookie")
                .to_str()
                .unwrap()
                .contains("Max-Age=0")
        );
    }
}

#[tokio::test]
async fn after_logout_the_cookie_no_longer_opens_anything() {
    let fixture = auth_fixture();
    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .assert_status_ok();

    fixture
        .server
        .post("/api/auth/logout")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .content_type("application/json")
        .await;

    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", other_cookie())
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn a_store_that_is_down_is_a_503_and_the_session_is_not_pretended_gone() {
    let fixture = auth_fixture();
    fixture.ports.sessions.fail_with(StorageError::Unavailable);

    let response = fixture
        .server
        .post("/api/auth/logout")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .content_type("application/json")
        .await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE");
    assert!(response.maybe_header("set-cookie").is_none());
}
