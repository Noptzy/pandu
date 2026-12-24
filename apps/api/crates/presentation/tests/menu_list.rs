#[path = "common/kitchen_read.rs"]
mod kitchen_read;

use axum::http::StatusCode;
use kitchen_read::read;
use pandu_domain::StorageError;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};

#[tokio::test]
async fn the_list_carries_the_figures_and_totals_the_screen_needs() {
    let fixture = auth_fixture();

    let response = read(&fixture, "/api/menu").await;

    response.assert_status_ok();
    response.assert_header("cache-control", "no-store");
    let body = response.json::<Value>();
    assert_eq!(body["data"][0]["name"], "Cappuccino");
    assert_eq!(body["data"][0]["shelfLifeDays"], 3);
    assert_eq!(body["data"][0]["salesCount"], 1);
    assert_eq!(body["data"][0]["dailySales"], 12.0);
    assert_eq!(
        body["meta"],
        json!({"page": 1, "pageSize": 10, "totalPages": 1, "totalItems": 1,
               "isTotalExact": true, "hasNext": false})
    );
}

#[tokio::test]
async fn a_search_that_matches_nothing_is_an_empty_page_not_an_error() {
    let fixture = auth_fixture();

    let body = read(&fixture, "/api/menu?search=zzz").await.json::<Value>();

    assert_eq!(body["data"], json!([]));
    assert_eq!(body["meta"]["totalItems"], 0);
}

#[tokio::test]
async fn wrong_parameters_name_the_parameter() {
    let fixture = auth_fixture();

    for (url, location) in [
        ("/api/menu?sort=name;drop", "query.sort"),
        ("/api/menu?order=up", "query.order"),
        ("/api/menu?pageSize=1000", "query.pageSize"),
        ("/api/menu?category=barang", "query.category"),
    ] {
        let response = read(&fixture, url).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(response.json::<Value>()["errors"][0]["location"], location);
    }
    read(&fixture, "/api/menu?page=abc")
        .await
        .assert_status(StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_store_outage_is_a_503_without_details() {
    let fixture = auth_fixture();
    fixture.kitchen.store.fail_with(StorageError::Unavailable);

    let response = read(&fixture, "/api/menu").await;

    response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.json::<Value>()["code"], "UNAVAILABLE");
}
