#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use axum_test::TestResponse;
use pandu_testkit::auth_server::{AuthFixture, auth_fixture, other_cookie, owner_cookie};
use pandu_testkit::decision_seed::SEEDED_WATCHLIST_ID;
use serde_json::Value;
use signed::signed;

async fn remove(fixture: &AuthFixture, id: &str, cookie: String) -> TestResponse {
    signed(
        fixture.server.delete(&format!("/api/watchlist/{id}")),
        cookie,
    )
    .await
}

#[tokio::test]
async fn the_owner_removes_an_item_once() {
    let fixture = auth_fixture();
    let id = SEEDED_WATCHLIST_ID.to_string();

    let first = remove(&fixture, &id, owner_cookie()).await;
    let second = remove(&fixture, &id, owner_cookie()).await;

    first.assert_status(StatusCode::NO_CONTENT);
    second.assert_status(StatusCode::NOT_FOUND);
    assert_eq!(fixture.decisions.watchlist.items().len(), 0);
}

#[tokio::test]
async fn another_business_gets_404_and_the_item_stays() {
    let fixture = auth_fixture();

    let response = remove(&fixture, &SEEDED_WATCHLIST_ID.to_string(), other_cookie()).await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_eq!(fixture.decisions.watchlist.items().len(), 1);
}

#[tokio::test]
async fn a_malformed_id_is_a_404_problem() {
    let fixture = auth_fixture();

    let response = remove(&fixture, "1%20or%201=1", owner_cookie()).await;

    response.assert_status(StatusCode::NOT_FOUND);
    assert_eq!(response.json::<Value>()["code"], "NOT_FOUND");
}
