#![cfg(feature = "integration")]

use chrono::Utc;
use pandu_infrastructure::db::entities::{business, user};
use pandu_testkit::start_postgres;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait, ModelTrait};
use uuid::Uuid;

fn user_row(email: &str) -> user::ActiveModel {
    user::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set("Rani Lestari".to_owned()),
        email: Set(email.to_owned()),
        password_hash: Set("hash".to_owned()),
        created_at: Set(Utc::now().fixed_offset()),
        updated_at: Set(Utc::now().fixed_offset()),
    }
}

#[tokio::test]
async fn maps_every_column_of_a_user() {
    let postgres = start_postgres().await.unwrap();

    let saved = user_row("rani@kopi.id")
        .insert(&postgres.connection)
        .await
        .unwrap();

    let found = user::Entity::find_by_id(saved.id)
        .one(&postgres.connection)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found.name, "Rani Lestari");
    assert_eq!(found.email, "rani@kopi.id");
    assert_eq!(found.password_hash, "hash");
    assert!(found.updated_at >= found.created_at);
}

#[tokio::test]
async fn emails_differing_only_by_case_collide() {
    let postgres = start_postgres().await.unwrap();
    user_row("rani@kopi.id")
        .insert(&postgres.connection)
        .await
        .unwrap();

    let duplicate = user_row("RANI@Kopi.ID").insert(&postgres.connection).await;

    assert!(duplicate.is_err());
}

#[tokio::test]
async fn a_user_relates_to_its_one_business() {
    let postgres = start_postgres().await.unwrap();
    let owner = user_row("rani@kopi.id")
        .insert(&postgres.connection)
        .await
        .unwrap();
    business::ActiveModel {
        id: Set(Uuid::new_v4()),
        owner_id: Set(owner.id),
        name: Set("Kopi Senja".to_owned()),
        customers: Set(Some(serde_json::json!(["mahasiswa"]))),
        created_at: Set(Utc::now().fixed_offset()),
        updated_at: Set(Utc::now().fixed_offset()),
        ..Default::default()
    }
    .insert(&postgres.connection)
    .await
    .unwrap();

    let related = owner
        .find_related(business::Entity)
        .all(&postgres.connection)
        .await
        .unwrap();

    assert_eq!(related.len(), 1);
    assert_eq!(related[0].name, "Kopi Senja");
    assert_eq!(related[0].customers, Some(serde_json::json!(["mahasiswa"])));
}
