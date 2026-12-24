use axum::http::StatusCode;
use pandu_testkit::FakeTokenGenerator;
use pandu_testkit::auth_server::{
    ORIGIN, OWNER_EMAIL, PASSWORD, auth_fixture, insecure_fixture, owner_cookie, token_in,
};
use serde_json::{Value, json};

fn credentials(email: &str, password: &str) -> Value {
    json!({"email": email, "password": password})
}

#[tokio::test]
async fn signs_in_with_the_right_password_and_returns_the_same_shape_as_me() {
    let fixture = auth_fixture();

    let response = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&credentials(OWNER_EMAIL, PASSWORD))
        .await;

    response.assert_status_ok();
    let json = response.json::<Value>();
    assert_eq!(json["data"]["user"]["email"], OWNER_EMAIL);
    assert_eq!(json["data"]["business"]["name"], "Kopi Senja");
    assert_eq!(json["data"]["onboarded"], false);
    let cookie = response.header("set-cookie").to_str().unwrap().to_owned();
    assert!(cookie.contains("HttpOnly") && cookie.contains("Secure") && cookie.contains("Path=/"));
    assert!(fixture.ports.sessions.get(&token_in(&cookie)).is_some());
}

#[tokio::test]
async fn the_secure_flag_follows_the_setting() {
    let response = insecure_fixture()
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&credentials(OWNER_EMAIL, PASSWORD))
        .await;

    let cookie = response.header("set-cookie").to_str().unwrap().to_owned();

    assert!(cookie.contains("HttpOnly") && cookie.contains("SameSite=Lax"));
    assert!(!cookie.contains("Secure"));
}

#[tokio::test]
async fn signing_in_again_replaces_the_session_that_came_with_the_request() {
    let fixture = auth_fixture();
    let old = FakeTokenGenerator::token(101);

    let response = fixture
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&credentials(OWNER_EMAIL, PASSWORD))
        .await;

    response.assert_status_ok();
    let new = token_in(response.header("set-cookie").to_str().unwrap());
    assert_ne!(new, old);
    assert!(fixture.ports.sessions.get(&old).is_none());
    assert!(fixture.ports.sessions.get(&new).is_some());
}

#[tokio::test]
async fn a_wrong_password_and_an_unknown_email_look_exactly_the_same() {
    let fixture = auth_fixture();
    let mut seen = Vec::new();

    for (email, password) in [
        (OWNER_EMAIL, "salah-salah-salah"),
        ("tidak@ada.id", PASSWORD),
    ] {
        let response = fixture
            .server
            .post("/api/auth/login")
            .add_header("origin", ORIGIN)
            .json(&credentials(email, password))
            .await;

        response.assert_status(StatusCode::UNAUTHORIZED);
        response.assert_header("content-type", "application/problem+json");
        assert!(response.maybe_header("set-cookie").is_none());
        let mut json = response.json::<Value>();
        json.as_object_mut().unwrap().remove("requestId");
        seen.push(json);
    }

    assert_eq!(seen[0], seen[1]);
    assert_eq!(seen[0]["code"], "UNAUTHORIZED");
    assert!(!seen[0].to_string().contains(OWNER_EMAIL));
}
