#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_testkit::auth_server::{AuthFixture, auth_fixture};
use pandu_testkit::kitchen_seed::SEEDED_IMPORT_TOKEN;
use serde_json::{Value, json};

const MENU_URL: &str = "/api/menu/5b2e91c4-6a0d-4f17-b3d8-2a9c7e15c0f1";

async fn committed(fixture: &AuthFixture, body: Value) -> axum_test::TestResponse {
    write(fixture.server.post("/api/sales/import"))
        .json(&body)
        .await
}

#[tokio::test]
async fn a_token_imports_once() {
    let fixture = auth_fixture();
    let body = json!({"token": SEEDED_IMPORT_TOKEN});

    let first = committed(&fixture, body.clone()).await;
    let second = committed(&fixture, body).await;

    first.assert_status_ok();
    assert_eq!(first.json::<Value>(), json!({"data": {"imported": 1}}));
    second.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        second.json::<Value>()["errors"][0]["location"],
        "body.token"
    );
    assert_eq!(fixture.kitchen.store.stored_sales().len(), 2);
}

#[tokio::test]
async fn a_missing_token_or_a_menu_deleted_meanwhile_saves_nothing() {
    let fixture = auth_fixture();

    let empty = committed(&fixture, json!({})).await;
    write(fixture.server.delete(MENU_URL))
        .await
        .assert_status(StatusCode::NO_CONTENT);
    let changed = committed(&fixture, json!({"token": SEEDED_IMPORT_TOKEN})).await;

    empty.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    changed.assert_status(StatusCode::CONFLICT);
    assert_eq!(fixture.kitchen.store.stored_sales().len(), 0);
}
