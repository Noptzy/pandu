#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use pandu_domain::StorageError;
use pandu_testkit::auth_server::{AuthFixture, auth_fixture, other_cookie, owner_cookie};
use pandu_testkit::decision_seed::SEEDED_APPROVAL_ID;
use serde_json::{Value, json};
use signed::signed;

async fn list(fixture: &AuthFixture, query: &str) -> Value {
    signed(
        fixture.server.get(&format!("/api/approvals{query}")),
        owner_cookie(),
    )
    .await
    .json::<Value>()
}

#[tokio::test]
async fn the_owner_sees_the_pending_request_in_the_contract_shape() {
    let fixture = auth_fixture();

    let response = signed(fixture.server.get("/api/approvals"), owner_cookie()).await;

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    let record = response.json::<Value>()["data"][0].clone();
    assert_eq!(record["id"], SEEDED_APPROVAL_ID.to_string());
    assert_eq!(record["kind"], "save_watchlist");
    assert_eq!(record["status"], "pending");
    assert_eq!(record["decidedAt"], Value::Null);
    assert_eq!(record["decidedByName"], Value::Null);
    assert!(record["requestedAt"].is_string());
    assert!(record["title"].as_str().is_some_and(|t| !t.is_empty()));
    assert!(record["details"].is_array());
}

#[tokio::test]
async fn the_status_filter_moves_a_request_from_pending_to_decided() {
    let fixture = auth_fixture();
    let url = format!("/api/approvals/{SEEDED_APPROVAL_ID}/reject");

    signed(fixture.server.post(&url), owner_cookie())
        .await
        .assert_status_ok();

    assert_eq!(list(&fixture, "?status=pending").await["data"], json!([]));
    let decided = list(&fixture, "?status=decided").await;
    assert_eq!(decided["data"][0]["status"], "rejected");
    assert_eq!(decided["data"][0]["decidedByName"], "Rani Lestari");
}

#[tokio::test]
async fn an_unknown_status_filter_is_a_422_on_the_query() {
    let fixture = auth_fixture();

    let response = signed(
        fixture.server.get("/api/approvals?status=semua"),
        owner_cookie(),
    )
    .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let problem = response.json::<Value>();
    assert_eq!(problem["errors"][0]["location"], "query.status");
    assert_eq!(problem["errors"][0]["code"], "UNKNOWN_STATUS");
}

#[tokio::test]
async fn another_business_sees_none_of_the_requests() {
    let fixture = auth_fixture();

    let response = signed(fixture.server.get("/api/approvals"), other_cookie()).await;

    assert_eq!(response.json::<Value>()["data"], json!([]));
}

#[tokio::test]
async fn a_store_that_is_down_is_a_503_without_internals() {
    let fixture = auth_fixture();
    fixture
        .decisions
        .approvals
        .fail_next_with(StorageError::Unavailable);

    let response = signed(fixture.server.get("/api/approvals"), owner_cookie()).await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE");
}
