#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;

use account::{postgres, register};
use pandu_infrastructure::db::entities::production_weight;
use pandu_testkit::kitchen_world::moment;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};

#[tokio::test]
async fn one_row_per_business_whose_shares_make_one_hundred() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let row = |spoilage: i16| production_weight::ActiveModel {
        business_id: Set(business),
        preset: Set("custom".to_owned()),
        jual: Set(50),
        margin: Set(20),
        tumbuh: Set(10),
        putar: Set(10),
        biaya: Set(5),
        basi: Set(spoilage),
        updated_at: Set(moment(0).fixed_offset()),
    };

    let short = row(4).insert(&postgres.admin).await;
    let saved = row(5).insert(&postgres.admin).await.unwrap();
    let again = row(5).insert(&postgres.admin).await;
    let read = production_weight::Entity::find_by_id(business)
        .one(&postgres.admin)
        .await
        .unwrap()
        .unwrap();

    assert!(short.is_err());
    assert!(again.is_err());
    assert_eq!(read, saved);
}
