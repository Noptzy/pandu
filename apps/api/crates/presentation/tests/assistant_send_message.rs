#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use axum_test::TestResponse;
use pandu_application::assistant::limits::VISITOR_LIMIT;
use pandu_domain::approval::ApprovalStatus;
use pandu_testkit::auth_server::{
    AuthFixture, ORIGIN, assistant_fixture, expired_cookie, forged_cookie, owner_cookie,
};
use serde_json::{Value, json};
use signed::signed;

const URL: &str = "/api/assistant/messages";
const SAVE: &str = "Simpan Coblong ke daftar incaran";

async fn visitor(fixture: &AuthFixture, body: Value) -> TestResponse {
    fixture
        .server
        .post(URL)
        .add_header("origin", ORIGIN)
        .json(&body)
        .await
}

fn events(response: &TestResponse) -> Vec<(String, Value)> {
    response
        .text()
        .split("\n\n")
        .filter_map(|block| {
            let name = block.lines().find_map(|l| l.strip_prefix("event: "))?;
            let data = block.lines().find_map(|l| l.strip_prefix("data: "))?;
            Some((name.to_owned(), serde_json::from_str(data).ok()?))
        })
        .collect()
}

fn named<'a>(events: &'a [(String, Value)], name: &str) -> Option<&'a Value> {
    events
        .iter()
        .find(|(event, _)| event == name)
        .map(|(_, data)| data)
}

fn waiting(fixture: &AuthFixture) -> usize {
    fixture
        .decisions
        .approvals
        .all()
        .iter()
        .filter(|record| record.approval.status() == ApprovalStatus::Pending)
        .count()
}

#[tokio::test]
async fn an_owner_gets_a_plan_an_approval_and_an_answer_without_any_write() {
    let fixture = assistant_fixture();
    let before = waiting(&fixture);
    let saved = fixture.decisions.watchlist.items().len();

    let response = signed(fixture.server.post(URL), owner_cookie())
        .json(&json!({ "message": SAVE }))
        .await;

    response.assert_status_ok();
    response.assert_header("content-type", "text/event-stream");
    response.assert_header("x-accel-buffering", "no");
    let events = events(&response);
    assert_eq!(events[0].0, "conversation");
    assert!(named(&events, "plan").is_some());
    assert!(named(&events, "step").is_some());
    assert_eq!(
        named(&events, "approval").unwrap()["kind"],
        "save_watchlist"
    );
    assert_eq!(named(&events, "answer").unwrap()["mode"], "local");
    assert_eq!(waiting(&fixture), before + 1);
    assert_eq!(fixture.decisions.watchlist.items().len(), saved);
}

#[tokio::test]
async fn a_visitor_asking_to_save_is_invited_to_sign_in() {
    let fixture = assistant_fixture();
    let before = fixture.decisions.approvals.all().len();

    let response = visitor(&fixture, json!({ "message": SAVE })).await;

    response.assert_status_ok();
    let events = events(&response);
    assert!(named(&events, "signin").is_some());
    assert_eq!(named(&events, "approval"), None);
    assert_eq!(fixture.decisions.approvals.all().len(), before);
}

#[tokio::test]
async fn a_visitor_is_stopped_after_the_allowance_with_a_retry_hint() {
    let fixture = assistant_fixture();
    for _ in 0..VISITOR_LIMIT.max_hits {
        visitor(&fixture, json!({ "message": "halo" }))
            .await
            .assert_status_ok();
    }

    let blocked = visitor(&fixture, json!({ "message": "halo" })).await;

    blocked.assert_status(StatusCode::TOO_MANY_REQUESTS);
    blocked.assert_header("retry-after", VISITOR_LIMIT.window.as_secs().to_string());
}

#[tokio::test]
async fn unusable_requests_are_refused_before_any_stream() {
    let fixture = assistant_fixture();

    for body in [
        json!({}),
        json!({ "message": "a".repeat(501) }),
        json!({ "message": "halo", "profile": "salon" }),
        json!({ "message": "halo", "conversationId": "x" }),
    ] {
        visitor(&fixture, body)
            .await
            .assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let foreign = json!({
        "message": "halo",
        "conversationId": "5b0d7f7e-2f7a-4f4e-9a55-1f2c7e0a9b11",
    });
    signed(fixture.server.post(URL), owner_cookie())
        .json(&foreign)
        .await
        .assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_cross_site_post_is_refused() {
    let fixture = assistant_fixture();

    fixture
        .server
        .post(URL)
        .add_header("origin", "https://jahat.example")
        .json(&json!({ "message": SAVE }))
        .await
        .assert_status(StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn every_session_cookie_of_the_name_is_tried_like_on_other_routes() {
    let fixture = assistant_fixture();
    let stale_first = format!(
        "{}; {}; {}",
        forged_cookie(),
        expired_cookie(),
        owner_cookie()
    );

    let response = signed(fixture.server.post(URL), stale_first)
        .json(&json!({ "message": SAVE }))
        .await;

    let events = events(&response);
    assert!(named(&events, "approval").is_some());
    assert_eq!(named(&events, "signin"), None);
}

#[tokio::test]
async fn only_dead_session_cookies_leave_a_visitor() {
    let fixture = assistant_fixture();
    let dead = format!("{}; {}", forged_cookie(), expired_cookie());

    let response = signed(fixture.server.post(URL), dead)
        .json(&json!({ "message": SAVE }))
        .await;

    let events = events(&response);
    assert!(named(&events, "signin").is_some());
    assert_eq!(named(&events, "approval"), None);
}
