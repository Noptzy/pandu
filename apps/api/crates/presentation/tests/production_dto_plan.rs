use chrono::{TimeZone, Utc};
use pandu_domain::menu::Unit;
use pandu_domain::production::{PlanLine, ProductionPlan};
use pandu_presentation::production::dto::{PlanEnvelope, PlanResponse};
use serde_json::json;
use uuid::Uuid;

#[test]
fn a_plan_adds_up_its_lines_and_no_plan_is_null() {
    let line = |quantity| PlanLine {
        menu_item_id: Uuid::from_u128(1),
        name: "Cappuccino".to_owned(),
        unit: Unit::Piece,
        quantity,
    };
    let plan = ProductionPlan {
        id: Uuid::from_u128(2),
        business_id: Uuid::from_u128(3),
        plan_date: "2026-12-19".parse().unwrap(),
        approved_at: Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap(),
        lines: vec![line(3), line(4)],
    };

    let shown = serde_json::to_value(PlanResponse::from(&plan)).unwrap();
    let absent = serde_json::to_value(PlanEnvelope { data: None }).unwrap();

    assert_eq!(shown["totalQuantity"], 7);
    assert_eq!(shown["items"][0]["unit"], "pcs");
    assert!(shown.get("businessId").is_none());
    assert_eq!(absent, json!({"data": null}));
}
