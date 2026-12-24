#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};

fn body(name: &str) -> Value {
    json!({"name": name, "price": 12_000, "cost": 4_000, "stock": 0, "shelfLifeDays": 1})
}

#[tokio::test]
async fn a_new_menu_is_201_with_defaults_and_no_sales() {
    let fixture = auth_fixture();

    let response = write(fixture.server.post("/api/menu"))
        .json(&body("Teh Tarik"))
        .await;

    response.assert_status(StatusCode::CREATED);
    let data = &response.json::<Value>()["data"];
    assert_eq!(data["category"], "lainnya");
    assert_eq!(data["unit"], "porsi");
    assert_eq!(data["salesCount"], 0);
    assert_eq!(fixture.kitchen.store.menu_items().len(), 2);
}

#[tokio::test]
async fn an_empty_form_points_at_every_missing_field() {
    let fixture = auth_fixture();

    let response = write(fixture.server.post("/api/menu"))
        .json(&json!({}))
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let errors = response.json::<Value>()["errors"].clone();
    let locations: Vec<&str> = errors
        .as_array()
        .unwrap()
        .iter()
        .map(|error| error["location"].as_str().unwrap())
        .collect();
    assert_eq!(
        locations,
        [
            "body.name",
            "body.price",
            "body.cost",
            "body.stock",
            "body.shelfLifeDays"
        ]
    );
}

#[tokio::test]
async fn a_taken_name_is_a_409_on_the_name() {
    let fixture = auth_fixture();

    let response = write(fixture.server.post("/api/menu"))
        .json(&body("cappuccino"))
        .await;

    response.assert_status(StatusCode::CONFLICT);
    assert_eq!(
        response.json::<Value>()["errors"][0]["location"],
        "body.name"
    );
}

#[tokio::test]
async fn numbers_that_are_not_whole_numbers_are_refused() {
    let fixture = auth_fixture();
    let mut odd = body("Teh Tarik");
    odd["price"] = json!(12_000.5);

    let response = write(fixture.server.post("/api/menu")).json(&odd).await;

    assert!(response.status_code().is_client_error());
    assert_eq!(fixture.kitchen.store.menu_items().len(), 1);
}
