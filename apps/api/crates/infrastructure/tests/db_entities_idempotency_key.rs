#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;

use account::{postgres, register};
use chrono::{SubsecRound, Utc};
use pandu_infrastructure::db::entities::idempotency_key;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use uuid::Uuid;

#[tokio::test]
async fn a_row_reads_back_with_its_bytes_and_a_key_is_unique_per_business() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let row = idempotency_key::ActiveModel {
        business_id: Set(business),
        key: Set(Uuid::from_u128(3)),
        request_hash: Set("a".repeat(64)),
        status: Set(Some(201)),
        content_type: Set(None),
        body: Set(Some(vec![0, 255])),
        created_at: Set(Utc::now().trunc_subsecs(3).fixed_offset()),
    };

    let saved = row.clone().insert(&postgres.admin).await.unwrap();
    let read = idempotency_key::Entity::find_by_id((business, Uuid::from_u128(3)))
        .one(&postgres.admin)
        .await
        .unwrap();

    assert_eq!(read, Some(saved));
    assert!(row.insert(&postgres.admin).await.is_err());
}
