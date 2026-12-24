#![cfg(feature = "integration")]

use chrono::Utc;
use pandu_infrastructure::db::entities::{business, user};
use pandu_testkit::start_postgres;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, DatabaseConnection};
use serde_json::json;
use uuid::Uuid;

async fn owner(db: &DatabaseConnection) -> Uuid {
    user::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set("Rani Lestari".to_owned()),
        email: Set(format!("{}@kopi.id", Uuid::new_v4())),
        password_hash: Set("hash".to_owned()),
        created_at: Set(Utc::now().fixed_offset()),
        updated_at: Set(Utc::now().fixed_offset()),
    }
    .insert(db)
    .await
    .unwrap()
    .id
}

fn row(owner_id: Uuid) -> business::ActiveModel {
    business::ActiveModel {
        id: Set(Uuid::new_v4()),
        owner_id: Set(owner_id),
        name: Set("Kopi Senja".to_owned()),
        created_at: Set(Utc::now().fixed_offset()),
        updated_at: Set(Utc::now().fixed_offset()),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_new_business_has_no_answers_yet() {
    let postgres = start_postgres().await.unwrap();
    let owner_id = owner(&postgres.connection).await;

    let saved = row(owner_id).insert(&postgres.connection).await.unwrap();

    assert_eq!(saved.stage, None);
    assert_eq!(saved.area_id, None);
    assert_eq!(saved.fnb_type, None);
    assert_eq!(saved.customers, None);
    assert_eq!(saved.price_range, None);
}

#[tokio::test]
async fn one_owner_can_have_only_one_business() {
    let postgres = start_postgres().await.unwrap();
    let owner_id = owner(&postgres.connection).await;
    row(owner_id).insert(&postgres.connection).await.unwrap();

    assert!(row(owner_id).insert(&postgres.connection).await.is_err());
}

#[tokio::test]
async fn a_business_needs_an_existing_owner() {
    let postgres = start_postgres().await.unwrap();

    assert!(
        row(Uuid::new_v4())
            .insert(&postgres.connection)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn customers_must_be_a_json_array() {
    let postgres = start_postgres().await.unwrap();
    for (value, accepted) in [
        (json!([]), true),
        (json!(["mahasiswa"]), true),
        (json!({"a": 1}), false),
        (json!("mahasiswa"), false),
    ] {
        let owner_id = owner(&postgres.connection).await;
        let mut active = row(owner_id);
        active.customers = Set(Some(value.clone()));

        assert_eq!(
            active.insert(&postgres.connection).await.is_ok(),
            accepted,
            "{value}"
        );
    }
}

#[tokio::test]
async fn an_area_that_does_not_exist_is_refused() {
    let postgres = start_postgres().await.unwrap();
    let owner_id = owner(&postgres.connection).await;
    let mut active = row(owner_id);
    active.area_id = Set(Some(7));

    assert!(active.insert(&postgres.connection).await.is_err());
}
