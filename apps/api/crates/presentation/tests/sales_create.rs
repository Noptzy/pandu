#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};

fn body() -> Value {
    json!({"date": "2026-12-17", "menuItemId": "5b2e91c4-6a0d-4f17-b3d8-2a9c7e15c0f1",
           "quantity": 2, "revenue": 48_000})
}

#[tokio::test]
async fn a_sale_is_201_with_the_menu_name() {
    let fixture = auth_fixture();

    let response = write(fixture.server.post("/api/sales")).json(&body()).await;

    response.assert_status(StatusCode::CREATED);
    assert_eq!(
        response.json::<Value>()["data"]["productName"],
        "Cappuccino"
    );
    assert_eq!(fixture.kitchen.store.stored_sales().len(), 2);
}

#[tokio::test]
async fn wrong_values_point_at_their_field_and_save_nothing() {
    let fixture = auth_fixture();
    for (field, value, location) in [
        ("date", json!("2027-01-01"), "body.date"),
        ("menuItemId", json!("bukan-uuid"), "body.menuItemId"),
        ("quantity", json!(0), "body.quantity"),
        ("revenue", json!(-1), "body.revenue"),
    ] {
        let mut wrong = body();
        wrong[field] = value;

        let response = write(fixture.server.post("/api/sales")).json(&wrong).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(response.json::<Value>()["errors"][0]["location"], location);
    }
    assert_eq!(fixture.kitchen.store.stored_sales().len(), 1);
}
