#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};

const MENU_URL: &str = "/api/menu/5b2e91c4-6a0d-4f17-b3d8-2a9c7e15c0f1";

#[tokio::test]
async fn a_partial_change_keeps_the_rest() {
    let fixture = auth_fixture();

    let response = write(fixture.server.patch(MENU_URL))
        .json(&json!({"stock": 9}))
        .await;

    response.assert_status_ok();
    let data = &response.json::<Value>()["data"];
    assert_eq!(data["stock"], 9);
    assert_eq!(data["name"], "Cappuccino");
}

#[tokio::test]
async fn a_change_that_would_sell_below_cost_is_refused() {
    let fixture = auth_fixture();

    let response = write(fixture.server.patch(MENU_URL))
        .json(&json!({"price": 1}))
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json::<Value>()["errors"][0]["location"],
        "body.cost"
    );
}

#[tokio::test]
async fn an_unknown_or_malformed_id_is_not_updated() {
    let fixture = auth_fixture();
    let unknown = "/api/menu/00000000-0000-0000-0000-000000000000";

    write(fixture.server.patch(unknown))
        .json(&json!({}))
        .await
        .assert_status(StatusCode::NOT_FOUND);
    let malformed = write(fixture.server.patch("/api/menu/bukan-uuid"))
        .json(&json!({}))
        .await;

    assert!(malformed.status_code().is_client_error());
}
