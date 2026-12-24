#[path = "common/kitchen_read.rs"]
mod kitchen_read;

use axum::http::StatusCode;
use kitchen_read::read;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::Value;

#[tokio::test]
async fn sales_are_listed_with_the_product_name_and_totals() {
    let fixture = auth_fixture();

    let response = read(&fixture, "/api/sales?from=2026-12-01&to=2026-12-31").await;

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    let body = response.json::<Value>();
    assert_eq!(body["data"][0]["productName"], "Cappuccino");
    assert_eq!(body["data"][0]["date"], "2026-12-16");
    assert_eq!(body["meta"]["totalItems"], 1);
}

#[tokio::test]
async fn broken_ranges_and_deep_pages_name_the_parameter() {
    let fixture = auth_fixture();

    for (url, location) in [
        ("/api/sales?from=kemarin", "query.from"),
        ("/api/sales?to=2026-13-01", "query.to"),
        ("/api/sales?from=2026-12-02&to=2026-12-01", "query.from"),
        ("/api/sales?page=100000&pageSize=100", "query.page"),
    ] {
        let response = read(&fixture, url).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(response.json::<Value>()["errors"][0]["location"], location);
    }
}
