#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_domain::ports::SheetError;
use pandu_presentation::sales::PREVIEW_BODY_LIMIT;
use pandu_testkit::auth_server::{AuthFixture, auth_fixture};
use serde_json::{Value, json};

const URL: &str = "/api/sales/import/preview";

fn sized(characters: usize) -> Value {
    json!({"fileName": "jual.csv", "contentBase64": "A".repeat(characters)})
}

async fn previewed(fixture: &AuthFixture, body: &Value) -> axum_test::TestResponse {
    write(fixture.server.post(URL)).json(body).await
}

#[tokio::test]
async fn rows_come_back_with_status_summary_and_token() {
    let fixture = auth_fixture();

    let response = write(fixture.server.post(URL)).json(&sized(4)).await;

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    let data = &response.json::<Value>()["data"];
    assert_eq!(data["summary"]["valid"], 1);
    assert_eq!(data["rows"][0]["status"], "valid");
    assert_eq!(data["rows"][0]["productName"], "Cappuccino");
    assert!(data["token"].is_string() && data["expiresAt"].is_string());
    assert_eq!(fixture.kitchen.store.stored_sales().len(), 1);
}

#[tokio::test]
async fn this_route_alone_accepts_more_than_the_default_body() {
    let fixture = auth_fixture();

    let large = write(fixture.server.post(URL))
        .json(&sized(2 * 1024 * 1024))
        .await;
    let elsewhere = write(fixture.server.post("/api/menu"))
        .json(&json!({"name": "x".repeat(2 * 1024 * 1024)}))
        .await;

    large.assert_status_ok();
    elsewhere.assert_status(StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn a_body_above_the_route_limit_is_413() {
    let fixture = auth_fixture();

    let response = previewed(&fixture, &sized(PREVIEW_BODY_LIMIT)).await;

    response.assert_status(StatusCode::PAYLOAD_TOO_LARGE);
    response.assert_header("content-type", "application/problem+json");
}

#[tokio::test]
async fn reader_refusals_are_explained_and_a_busy_reader_is_503() {
    let fixture = auth_fixture();

    fixture.kitchen.reader.fail_with(SheetError::TooLarge);
    let large = previewed(&fixture, &sized(4)).await;
    fixture.kitchen.reader.fail_with(SheetError::Busy);
    let busy = previewed(&fixture, &sized(4)).await;

    large.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(large.json::<Value>()["errors"][0]["code"], "FILE_TOO_LARGE");
    busy.assert_status(StatusCode::SERVICE_UNAVAILABLE);
}
