#![cfg(feature = "integration")]

use chrono::{DateTime, Utc};
use pandu_domain::user::UserRepository;
use pandu_infrastructure::db::entities::approval;
use pandu_infrastructure::db::repository::SeaOrmUserRepository;
use pandu_testkit::{sample_account, start_postgres};
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use serde_json::json;
use uuid::Uuid;

fn row(business_id: Uuid) -> approval::ActiveModel {
    let now = DateTime::from_timestamp_micros(Utc::now().timestamp_micros())
        .unwrap()
        .fixed_offset();
    approval::ActiveModel {
        id: Set(Uuid::new_v4()),
        business_id: Set(business_id),
        kind: Set("save_watchlist".to_owned()),
        payload: Set(json!({ "areaId": 3, "profile": "coffee" })),
        title: Set("Simpan".to_owned()),
        description: Set("Menunggu".to_owned()),
        details: Set(json!([])),
        status: Set("pending".to_owned()),
        requested_at: Set(now),
        decided_by: Set(None),
        decided_at: Set(None),
        executed_at: Set(None),
    }
}

#[tokio::test]
async fn a_saved_row_reads_back_exactly_with_its_json_columns() {
    let postgres = start_postgres().await.unwrap();
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    SeaOrmUserRepository::new(postgres.connection.clone())
        .register(&account)
        .await
        .unwrap();

    let saved = row(account.business.id())
        .insert(&postgres.admin)
        .await
        .unwrap();
    let read = approval::Entity::find_by_id(saved.id)
        .one(&postgres.admin)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(read, saved);
    assert_eq!(read.payload["areaId"], 3);
}

#[tokio::test]
async fn a_request_needs_an_existing_business() {
    let postgres = start_postgres().await.unwrap();

    let refused = row(Uuid::new_v4()).insert(&postgres.admin).await;

    assert!(refused.is_err());
}
