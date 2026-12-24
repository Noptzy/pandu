#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use chrono::TimeDelta;
use pandu_domain::ports::Clock;
use pandu_testkit::auth_server::{
    AuthFixture, auth_fixture, cookie_of, forged_cookie, owner_cookie,
};
use signed::signed;

fn last_active(fixture: &AuthFixture) -> chrono::DateTime<chrono::Utc> {
    let token = pandu_testkit::FakeTokenGenerator::token(101);
    fixture.ports.sessions.get(&token).unwrap().0.last_active_at
}

#[tokio::test]
async fn reading_leaves_the_idle_clock_running() {
    let fixture = auth_fixture();
    let before = last_active(&fixture);
    fixture.ports.clock.advance(TimeDelta::minutes(20));

    fixture
        .server
        .get("/api/auth/me")
        .add_header("cookie", owner_cookie())
        .await
        .assert_status_ok();

    assert_eq!(last_active(&fixture), before);
}

#[tokio::test]
async fn an_activity_ping_answers_204_and_extends_the_session() {
    let fixture = auth_fixture();
    fixture.ports.clock.advance(TimeDelta::minutes(20));

    let response = signed(fixture.server.post("/api/auth/activity"), owner_cookie()).await;

    response.assert_status(StatusCode::NO_CONTENT);
    response.assert_header("cache-control", "no-store");
    assert_eq!(last_active(&fixture), fixture.ports.clock.now());
}

#[tokio::test]
async fn an_idle_session_cannot_be_revived_by_a_ping() {
    let fixture = auth_fixture();
    fixture.ports.clock.advance(TimeDelta::minutes(31));

    let response = signed(fixture.server.post("/api/auth/activity"), owner_cookie()).await;

    response.assert_status_unauthorized();
}

#[tokio::test]
async fn a_junk_or_forged_cookie_listed_first_does_not_hide_the_real_one() {
    let fixture = auth_fixture();
    for first in [
        "pandu_session=sampah".to_owned(),
        forged_cookie(),
        cookie_of(103),
    ] {
        let response = fixture
            .server
            .get("/api/auth/me")
            .add_header("cookie", format!("{first}; {}", owner_cookie()))
            .await;

        response.assert_status_ok();
    }
}

#[tokio::test]
async fn logging_out_revokes_every_session_cookie_sent() {
    let fixture = auth_fixture();
    let cookies = format!("{}; {}", owner_cookie(), cookie_of(102));

    signed(fixture.server.post("/api/auth/logout"), cookies)
        .await
        .assert_status(StatusCode::NO_CONTENT);

    for number in [101, 102] {
        let token = pandu_testkit::FakeTokenGenerator::token(number);
        assert!(fixture.ports.sessions.get(&token).is_none());
    }
}
