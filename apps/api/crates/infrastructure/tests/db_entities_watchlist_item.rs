#![cfg(feature = "integration")]

#[path = "common/seeded.rs"]
mod seeded;

use chrono::{DateTime, Utc};
use pandu_domain::user::UserRepository;
use pandu_infrastructure::db::entities::watchlist_item;
use pandu_infrastructure::db::repository::SeaOrmUserRepository;
use pandu_testkit::sample_account;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait};
use seeded::seeded_postgres;
use uuid::Uuid;

#[tokio::test]
async fn a_saved_row_reads_back_exactly_and_one_spot_is_kept_once() {
    let postgres = seeded_postgres().await;
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    SeaOrmUserRepository::new(postgres.connection.clone())
        .register(&account)
        .await
        .unwrap();
    let row = || watchlist_item::ActiveModel {
        id: Set(Uuid::new_v4()),
        business_id: Set(account.business.id()),
        area_id: Set(3),
        profile: Set("coffee".to_owned()),
        note: Set(None),
        saved_by: Set("owner".to_owned()),
        saved_by_user: Set(account.user.id()),
        created_at: Set(
            DateTime::from_timestamp_micros(Utc::now().timestamp_micros())
                .unwrap()
                .fixed_offset(),
        ),
    };

    let saved = row().insert(&postgres.admin).await.unwrap();
    let read = watchlist_item::Entity::find_by_id(saved.id)
        .one(&postgres.admin)
        .await
        .unwrap()
        .unwrap();
    let twice = row().insert(&postgres.admin).await;

    assert_eq!(read, saved);
    assert!(twice.is_err());
}
