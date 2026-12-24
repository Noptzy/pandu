#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;

use account::{postgres, register};
use pandu_infrastructure::db::entities::production_plan;
use pandu_testkit::kitchen_world::{day, moment};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn lines_are_stored_as_a_json_list_and_nothing_else() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let row = |lines: serde_json::Value| production_plan::ActiveModel {
        id: Set(Uuid::new_v4()),
        business_id: Set(business),
        plan_date: Set(day("2026-12-19")),
        lines: Set(lines),
        approved_at: Set(moment(0).fixed_offset()),
    };
    let lines = json!([{"menuItemId": Uuid::from_u128(1), "quantity": 3}]);

    let saved = row(lines.clone()).insert(&postgres.admin).await.unwrap();
    let object = row(json!({"a": 1})).insert(&postgres.admin).await;
    let read = production_plan::Entity::find_by_id(saved.id)
        .one(&postgres.admin)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(read.lines, lines);
    assert!(object.is_err());
}
