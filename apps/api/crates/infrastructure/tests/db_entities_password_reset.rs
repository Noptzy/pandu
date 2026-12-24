#![cfg(feature = "integration")]

use chrono::{TimeDelta, Utc};
use pandu_infrastructure::db::entities::{password_reset, user};
use pandu_testkit::start_postgres;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, EntityTrait, ModelTrait};
use uuid::Uuid;

const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const OTHER_HASH: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

async fn user_row(postgres: &pandu_testkit::TestPostgres, email: &str) -> user::Model {
    user::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set("Rani Lestari".to_owned()),
        email: Set(email.to_owned()),
        password_hash: Set("hash".to_owned()),
        created_at: Set(Utc::now().fixed_offset()),
        updated_at: Set(Utc::now().fixed_offset()),
    }
    .insert(&postgres.connection)
    .await
    .unwrap()
}

fn reset_row(hash: &str, user_id: Uuid) -> password_reset::ActiveModel {
    let now = Utc::now().fixed_offset();
    password_reset::ActiveModel {
        token_hash: Set(hash.to_owned()),
        user_id: Set(user_id),
        expires_at: Set(now + TimeDelta::minutes(30)),
        used_at: Set(None),
        created_at: Set(now),
    }
}

#[tokio::test]
async fn maps_every_column_of_a_reset_row() {
    let postgres = start_postgres().await.unwrap();
    let owner = user_row(&postgres, "rani@kopi.id").await;

    let saved = reset_row(HASH, owner.id)
        .insert(&postgres.connection)
        .await
        .unwrap();

    let found = password_reset::Entity::find_by_id(HASH)
        .one(&postgres.connection)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(found.user_id, owner.id);
    assert_eq!(found.used_at, None);
    assert_eq!(found.expires_at, saved.expires_at);
    assert!(found.expires_at > found.created_at);
}

#[tokio::test]
async fn a_user_can_be_followed_to_its_reset_rows() {
    let postgres = start_postgres().await.unwrap();
    let owner = user_row(&postgres, "rani@kopi.id").await;
    reset_row(HASH, owner.id)
        .insert(&postgres.connection)
        .await
        .unwrap();
    let mut spent = reset_row(OTHER_HASH, owner.id);
    spent.used_at = Set(Some(Utc::now().fixed_offset()));
    spent.insert(&postgres.connection).await.unwrap();

    let rows = owner
        .find_related(password_reset::Entity)
        .all(&postgres.connection)
        .await
        .unwrap();

    assert_eq!(rows.len(), 2);
}

#[tokio::test]
async fn the_hash_is_the_primary_key_and_must_be_sixty_four_characters() {
    let postgres = start_postgres().await.unwrap();
    let owner = user_row(&postgres, "rani@kopi.id").await;
    reset_row(HASH, owner.id)
        .insert(&postgres.connection)
        .await
        .unwrap();

    let duplicate = reset_row(HASH, owner.id).insert(&postgres.connection).await;
    let short = reset_row("pendek", owner.id)
        .insert(&postgres.connection)
        .await;

    assert!(duplicate.is_err());
    assert!(short.is_err());
}

#[tokio::test]
async fn deleting_the_user_deletes_its_reset_rows() {
    let postgres = start_postgres().await.unwrap();
    let owner = user_row(&postgres, "rani@kopi.id").await;
    let other = user_row(&postgres, "budi@warung.id").await;
    reset_row(HASH, owner.id)
        .insert(&postgres.connection)
        .await
        .unwrap();
    reset_row(OTHER_HASH, other.id)
        .insert(&postgres.connection)
        .await
        .unwrap();

    user::Entity::delete_by_id(owner.id)
        .exec(&postgres.connection)
        .await
        .unwrap();

    let left = password_reset::Entity::find()
        .all(&postgres.connection)
        .await
        .unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].user_id, other.id);
}
