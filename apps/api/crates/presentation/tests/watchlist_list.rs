#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_testkit::auth_server::{auth_fixture, other_cookie, owner_cookie};
use pandu_testkit::decision_seed::{SEEDED_AREA_ID, SEEDED_WATCHLIST_ID};
use serde_json::{Value, json};
use signed::signed;

#[tokio::test]
async fn each_item_carries_the_score_the_area_list_shows() {
    let fixture = auth_fixture();

    let response = signed(fixture.server.get("/api/watchlist"), owner_cookie()).await;
    let areas = fixture
        .server
        .get("/api/areas?profile=coffee")
        .await
        .json::<Value>();

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    let item = response.json::<Value>()["data"][0].clone();
    let area = areas["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|area| area["id"] == SEEDED_AREA_ID)
        .unwrap();
    assert_eq!(item["id"], SEEDED_WATCHLIST_ID.to_string());
    assert_eq!(item["areaName"], area["name"]);
    assert_eq!(item["score"], area["score"]);
    assert_eq!(item["rank"], area["rank"]);
    assert_eq!(item["verdict"], area["verdict"]);
    assert_eq!(item["profile"], "kopi");
    assert_eq!(item["savedBy"], "owner");
    assert_eq!(item["savedByName"], "Rani Lestari");
}

#[tokio::test]
async fn another_business_sees_an_empty_list() {
    let fixture = auth_fixture();

    let response = signed(fixture.server.get("/api/watchlist"), other_cookie()).await;

    assert_eq!(response.json::<Value>()["data"], json!([]));
}

#[tokio::test]
async fn a_store_that_is_down_is_a_503() {
    let fixture = auth_fixture();
    fixture
        .decisions
        .watchlist
        .fail_next_with(StorageError::Unavailable);

    let response = signed(fixture.server.get("/api/watchlist"), owner_cookie()).await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
}
