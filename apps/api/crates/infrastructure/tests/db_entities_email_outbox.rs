#![cfg(feature = "integration")]

use chrono::{SubsecRound, Utc};
use pandu_infrastructure::db::entities::email_outbox;
use pandu_testkit::start_postgres;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use serde_json::json;
use uuid::Uuid;

#[tokio::test]
async fn a_row_reads_back_and_negative_attempts_are_refused() {
    let postgres = start_postgres().await.unwrap();
    let at = Utc::now().trunc_subsecs(3).fixed_offset();
    let row = |attempts: i32| email_outbox::ActiveModel {
        id: Set(Uuid::now_v7()),
        payload: Set(json!({ "kind": "resetLink", "email": "rani@kopi.id" })),
        attempts: Set(attempts),
        available_at: Set(at),
        created_at: Set(at),
    };

    let saved = row(0).insert(&postgres.connection).await.unwrap();
    let read = email_outbox::Entity::find_by_id(saved.id)
        .one(&postgres.connection)
        .await
        .unwrap();

    assert_eq!(read, Some(saved));
    assert!(row(-1).insert(&postgres.connection).await.is_err());
}
