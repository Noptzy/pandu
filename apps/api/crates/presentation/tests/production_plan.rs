#[path = "common/kitchen_read.rs"]
mod kitchen_read;

use chrono::TimeZone;
use kitchen_read::read;
use pandu_domain::menu::Unit;
use pandu_domain::production::{PlanLine, ProductionPlan};
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};
use uuid::Uuid;

#[tokio::test]
async fn no_approved_plan_is_null_data_and_a_saved_one_is_shown() {
    let fixture = auth_fixture();

    let before = read(&fixture, "/api/production/plan").await.json::<Value>();
    let plan = ProductionPlan {
        id: Uuid::from_u128(4),
        business_id: fixture.owner.business.id(),
        plan_date: "2026-12-19".parse().unwrap(),
        approved_at: chrono::Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap(),
        lines: vec![PlanLine {
            menu_item_id: Uuid::from_u128(1),
            name: "Cappuccino".to_owned(),
            unit: Unit::Glass,
            quantity: 32,
        }],
    };
    fixture.kitchen.production.seed_plan(plan);
    let after = read(&fixture, "/api/production/plan").await.json::<Value>();

    assert_eq!(before, json!({"data": null}));
    assert_eq!(after["data"]["totalQuantity"], 32);
    assert_eq!(after["data"]["items"][0]["unit"], "gelas");
    assert_eq!(after["data"]["planDate"], "2026-12-19");
}
