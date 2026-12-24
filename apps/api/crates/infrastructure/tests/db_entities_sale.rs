#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;
#[path = "common/stored_menu.rs"]
mod stored_menu;

use account::{postgres, register};
use pandu_infrastructure::db::entities::sale;
use pandu_testkit::kitchen_world::{day, moment};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use stored_menu::saved_menu;
use uuid::Uuid;

#[tokio::test]
async fn a_row_reads_back_and_zero_quantity_is_refused_by_the_table() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let item = saved_menu(&postgres, business, "Cappuccino").await;
    let row = |quantity: i32| sale::ActiveModel {
        id: Set(Uuid::new_v4()),
        business_id: Set(business),
        menu_item_id: Set(item.id),
        sold_on: Set(day("2026-12-17")),
        quantity: Set(quantity),
        revenue: Set(48_000),
        created_at: Set(moment(0).fixed_offset()),
    };

    let saved = row(2).insert(&postgres.admin).await.unwrap();
    let read = sale::Entity::find_by_id(saved.id)
        .one(&postgres.admin)
        .await
        .unwrap()
        .unwrap();
    let empty = row(0).insert(&postgres.admin).await;

    assert_eq!(read, saved);
    assert_eq!((read.sold_on, read.quantity), (day("2026-12-17"), 2));
    assert!(empty.is_err());
}
