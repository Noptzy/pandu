use pandu_domain::session::SessionToken;
use pandu_testkit::FakeTokenGenerator;
use pandu_testkit::auth_server::{
    ORIGIN, OTHER_EMAIL, OWNER_EMAIL, auth_fixture, cookie_of, expired_cookie, forged_cookie,
    insecure_fixture, malformed_cookie, other_cookie, owner_cookie, token_in,
};

#[tokio::test]
async fn the_server_knows_two_owners_with_their_own_live_sessions() {
    let fixture = auth_fixture();

    assert_eq!(fixture.owner.user.email().as_str(), OWNER_EMAIL);
    assert_eq!(fixture.other.user.email().as_str(), OTHER_EMAIL);
    assert!(
        fixture
            .ports
            .sessions
            .get(&FakeTokenGenerator::token(101))
            .is_some()
    );
    assert!(
        fixture
            .ports
            .sessions
            .get(&FakeTokenGenerator::token(102))
            .is_some()
    );
    assert!(
        fixture
            .ports
            .sessions
            .get(&FakeTokenGenerator::token(103))
            .is_some()
    );
    assert!(
        fixture
            .ports
            .sessions
            .get(&FakeTokenGenerator::token(999))
            .is_none()
    );
}

#[tokio::test]
async fn the_server_serves_the_api_and_the_secure_setting_is_switchable() {
    for (fixture, secure) in [(auth_fixture(), true), (insecure_fixture(), false)] {
        let response = fixture
            .server
            .post("/api/auth/logout")
            .add_header("origin", ORIGIN)
            .content_type("application/json")
            .await;

        let cookie = response.header("set-cookie").to_str().unwrap().to_owned();
        assert_eq!(cookie.contains("Secure"), secure);
    }
}

#[test]
fn the_cookies_are_well_formed_except_where_they_are_meant_not_to_be() {
    for cookie in [
        owner_cookie(),
        other_cookie(),
        expired_cookie(),
        forged_cookie(),
        cookie_of(5),
    ] {
        let value = cookie.strip_prefix("pandu_session=").unwrap();

        assert!(SessionToken::parse(value).is_some(), "{cookie}");
    }
    assert!(
        SessionToken::parse(malformed_cookie().strip_prefix("pandu_session=").unwrap()).is_none()
    );
}

#[test]
fn the_token_is_read_back_out_of_a_set_cookie_line() {
    let token = FakeTokenGenerator::token(7);
    let line = format!(
        "pandu_session={}; Max-Age=1; Path=/; HttpOnly",
        token.expose()
    );

    assert_eq!(token_in(&line), token);
}
