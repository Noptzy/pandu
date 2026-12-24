use axum::http::StatusCode;
use chrono::TimeDelta;
use pandu_domain::StorageError;
use pandu_domain::session::Session;
use pandu_testkit::FakeTokenGenerator;
use pandu_testkit::auth_server::{
    ORIGIN, OTHER_EMAIL, OWNER_EMAIL, auth_fixture, cookie_of, expired_cookie, forged_cookie,
    malformed_cookie, other_cookie, owner_cookie,
};
use serde_json::{Value, json};

#[tokio::test]
async fn returns_the_user_the_business_and_the_onboarding_state() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await;

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    assert_eq!(
        response.json::<Value>(),
        json!({"data": {
            "user": {
                "id": fixture.owner.user.id(),
                "name": "Rani Lestari",
                "firstName": "Rani",
                "email": OWNER_EMAIL
            },
            "business": {"id": fixture.owner.business.id(), "name": "Kopi Senja"},
            "onboarded": false
        }})
    );
}

#[tokio::test]
async fn each_owner_sees_only_their_own_account() {
    let fixture = auth_fixture();

    let other = fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", other_cookie())
        .await
        .json::<Value>();

    assert_eq!(other["data"]["user"]["email"], OTHER_EMAIL);
    assert_eq!(other["data"]["business"]["name"], "Warung Budi");
}

#[tokio::test]
async fn no_cookie_a_forged_cookie_a_malformed_cookie_and_an_expired_session_are_all_401() {
    let fixture = auth_fixture();

    for cookie in [
        None,
        Some(forged_cookie()),
        Some(malformed_cookie()),
        Some(expired_cookie()),
        Some("pandu_session=".to_owned()),
        Some("lain=1; pandu_sesion=x".to_owned()),
    ] {
        let mut request = fixture.server.get("/api/auth/me");
        if let Some(cookie) = &cookie {
            request = request.add_header("cookie", cookie.clone());
        }

        let response = request.await;

        response.assert_status(StatusCode::UNAUTHORIZED);
        response.assert_header("content-type", "application/problem+json");
        assert_eq!(
            response.json::<Value>()["code"],
            "UNAUTHORIZED",
            "{cookie:?}"
        );
    }
}

#[tokio::test]
async fn the_session_cookie_is_found_among_other_cookies() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", format!("tema=gelap; {}; lain=1", owner_cookie()))
        .await;

    response.assert_status_ok();
}

#[tokio::test]
async fn an_expired_session_is_removed_the_moment_it_is_seen() {
    let fixture = auth_fixture();

    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", expired_cookie())
        .await
        .assert_status(StatusCode::UNAUTHORIZED);

    assert!(
        fixture
            .ports
            .sessions
            .get(&FakeTokenGenerator::token(103))
            .is_none()
    );
}

#[tokio::test]
async fn thirty_idle_minutes_end_the_session_and_only_activity_keeps_it_alive() {
    let fixture = auth_fixture();
    for _ in 0..3 {
        fixture.ports.clock.advance(TimeDelta::minutes(25));
        fixture
            .server
            .post("/api/auth/activity")
            .add_header("cookie", owner_cookie())
            .add_header("origin", ORIGIN)
            .content_type("application/json")
            .await
            .assert_status(StatusCode::NO_CONTENT);
    }

    fixture.ports.clock.advance(TimeDelta::minutes(30));

    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_session_bound_to_a_business_that_is_not_the_users_is_403() {
    let fixture = auth_fixture();
    fixture.ports.sessions.seed(
        &FakeTokenGenerator::token(120),
        Session::start(
            fixture.owner.user.id(),
            fixture.other.business.id(),
            pandu_domain::ports::Clock::now(&fixture.ports.clock),
        ),
        std::time::Duration::from_mins(30),
    );

    let response = fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", cookie_of(120))
        .await;

    response.assert_status(StatusCode::FORBIDDEN);
    assert_eq!(response.json::<Value>()["code"], "FORBIDDEN");
}

#[tokio::test]
async fn a_store_that_is_down_is_a_generic_503() {
    let fixture = auth_fixture();
    fixture.ports.sessions.fail_with(StorageError::Unavailable);

    let response = fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert!(!response.text().contains("StorageError"));
}
