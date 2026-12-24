#[path = "common/kitchen_read.rs"]
mod kitchen_read;

use kitchen_read::read;
use pandu_testkit::auth_server::auth_fixture;
use pandu_testkit::kitchen_world::sample_sale;
use serde_json::{Value, json};

#[tokio::test]
async fn the_count_is_of_extra_copies_and_starts_at_zero() {
    let fixture = auth_fixture();

    let clean = read(&fixture, "/api/sales/duplicates")
        .await
        .json::<Value>();
    let item = fixture.kitchen.store.menu_items().remove(0);
    fixture
        .kitchen
        .store
        .seed_sale(sample_sale(&item, 5, "2026-12-16", 12));
    let doubled = read(&fixture, "/api/sales/duplicates")
        .await
        .json::<Value>();

    assert_eq!(clean, json!({"data": {"count": 0, "rows": []}}));
    assert_eq!(doubled["data"]["count"], 1);
    assert_eq!(doubled["data"]["rows"][0]["productName"], "Cappuccino");
}
