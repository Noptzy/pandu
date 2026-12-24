#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;

use account::{postgres, register};
use pandu_domain::menu::Unit;
use pandu_domain::production::{
    PlanLine, PlanWriter, Preset, ProductionPlan, ProductionRepository, WeightSetting, Weights,
};
use pandu_infrastructure::db::business_scope::enter_business;
use pandu_infrastructure::db::repository::SeaOrmProductionRepository;
use pandu_testkit::kitchen_world::{day, moment};
use sea_orm::TransactionTrait;
use uuid::Uuid;

fn plan(business_id: Uuid, seconds: i64, quantity: u32) -> ProductionPlan {
    ProductionPlan {
        id: Uuid::new_v4(),
        business_id,
        plan_date: day("2026-12-19"),
        approved_at: moment(seconds),
        lines: vec![PlanLine {
            menu_item_id: Uuid::new_v4(),
            name: "Latte".to_owned(),
            unit: Unit::Glass,
            quantity,
        }],
    }
}

#[tokio::test]
async fn weights_are_replaced_in_place_for_one_business_only() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let repository = SeaOrmProductionRepository::new(postgres.connection.clone());
    let custom = WeightSetting::Custom(Weights::new([0, 0, 0, 0, 0, 100]).unwrap());

    assert_eq!(repository.find_weights(business).await, Ok(None));
    repository
        .save_weights(business, &WeightSetting::Preset(Preset::Profit), moment(0))
        .await
        .unwrap();
    repository
        .save_weights(business, &custom, moment(1))
        .await
        .unwrap();

    assert_eq!(repository.find_weights(business).await, Ok(Some(custom)));
    assert_eq!(repository.find_weights(theirs).await, Ok(None));
}

#[tokio::test]
async fn the_latest_approved_plan_of_the_business_wins() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let theirs = register(&postgres, "budi@kopi.id").await;
    let repository = SeaOrmProductionRepository::new(postgres.connection.clone());
    let newest = plan(business, 20, 7);

    assert_eq!(repository.latest_plan(business).await, Ok(None));
    for found in [plan(business, 10, 1), newest.clone(), plan(theirs, 30, 9)] {
        let mut unit = postgres.connection.begin().await.unwrap();
        enter_business(&unit, found.business_id).await.unwrap();
        repository.insert_within(&mut unit, &found).await.unwrap();
        unit.commit().await.unwrap();
    }

    assert_eq!(repository.latest_plan(business).await, Ok(Some(newest)));
}
