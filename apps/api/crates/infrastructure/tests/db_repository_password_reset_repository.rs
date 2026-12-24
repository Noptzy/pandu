#![cfg(feature = "integration")]

use chrono::{DateTime, TimeDelta, Utc};
use pandu_domain::user::{Account, PasswordResetRepository, ResetToken, UserRepository};
use pandu_infrastructure::auth::digest::sha256_hex;
use pandu_infrastructure::db::entities::password_reset;
use pandu_infrastructure::db::repository::{SeaOrmPasswordResetRepository, SeaOrmUserRepository};
use pandu_testkit::{FakeTokenGenerator, TestPostgres, sample_account, start_postgres};
use sea_orm::{ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter};

const LIFETIME: TimeDelta = TimeDelta::minutes(30);

async fn world() -> (TestPostgres, SeaOrmPasswordResetRepository, Account) {
    let postgres = start_postgres().await.unwrap();
    let users = SeaOrmUserRepository::new(postgres.connection.clone());
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    users.register(&account).await.unwrap();
    let resets = SeaOrmPasswordResetRepository::new(postgres.connection.clone());
    (postgres, resets, account)
}

fn token(number: usize) -> ResetToken {
    FakeTokenGenerator::reset(number)
}

async fn issue(
    resets: &SeaOrmPasswordResetRepository,
    account: &Account,
    token: &ResetToken,
    at: DateTime<Utc>,
) {
    resets
        .issue(account.user.id(), token, at, at + LIFETIME)
        .await
        .unwrap();
}

#[tokio::test]
async fn an_issued_token_is_pending_until_the_exact_moment_it_expires() {
    let (_postgres, resets, account) = world().await;
    let now = Utc::now();
    issue(&resets, &account, &token(1), now).await;

    let at_start = resets.find_pending(&token(1), now).await.unwrap();
    let one_second_early = resets
        .find_pending(&token(1), now + LIFETIME - TimeDelta::seconds(1))
        .await
        .unwrap();
    let at_expiry = resets
        .find_pending(&token(1), now + LIFETIME)
        .await
        .unwrap();

    assert_eq!(at_start, Some(account.user.id()));
    assert_eq!(one_second_early, Some(account.user.id()));
    assert_eq!(at_expiry, None);
}

#[tokio::test]
async fn only_the_sha256_of_the_token_is_stored() {
    let (postgres, resets, account) = world().await;
    issue(&resets, &account, &token(1), Utc::now()).await;

    let rows = password_reset::Entity::find()
        .all(&postgres.connection)
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].token_hash, sha256_hex(token(1).expose()));
    assert_ne!(rows[0].token_hash, token(1).expose());
    assert!(!rows[0].token_hash.contains(token(1).expose()));
}

#[tokio::test]
async fn an_unknown_token_is_not_pending() {
    let (_postgres, resets, _) = world().await;

    assert_eq!(
        resets.find_pending(&token(9), Utc::now()).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn issuing_again_cancels_the_unused_tokens_of_that_user_only() {
    let (postgres, resets, account) = world().await;
    let users = SeaOrmUserRepository::new(postgres.connection.clone());
    let other = sample_account("budi@warung.id", "Warung Budi");
    users.register(&other).await.unwrap();
    let now = Utc::now();
    issue(&resets, &account, &token(1), now).await;
    resets
        .issue(other.user.id(), &token(2), now, now + LIFETIME)
        .await
        .unwrap();

    issue(&resets, &account, &token(3), now + TimeDelta::minutes(1)).await;

    assert_eq!(resets.find_pending(&token(1), now).await.unwrap(), None);
    assert_eq!(
        resets.find_pending(&token(3), now).await.unwrap(),
        Some(account.user.id())
    );
    assert_eq!(
        resets.find_pending(&token(2), now).await.unwrap(),
        Some(other.user.id())
    );
    let pending = password_reset::Entity::find()
        .filter(password_reset::Column::UsedAt.is_null())
        .count(&postgres.connection)
        .await
        .unwrap();
    assert_eq!(pending, 2);
}

#[tokio::test]
async fn twenty_simultaneous_requests_leave_exactly_one_pending_token() {
    let (postgres, resets, account) = world().await;
    let now = Utc::now();
    let mut tasks = Vec::new();
    for number in 1..=20 {
        let resets = resets.clone();
        let user_id = account.user.id();
        tasks.push(tokio::spawn(async move {
            resets
                .issue(user_id, &token(number), now, now + LIFETIME)
                .await
        }));
    }
    for task in tasks {
        task.await.unwrap().unwrap();
    }

    let pending = password_reset::Entity::find()
        .filter(password_reset::Column::UsedAt.is_null())
        .count(&postgres.connection)
        .await
        .unwrap();
    let all = password_reset::Entity::find()
        .count(&postgres.connection)
        .await
        .unwrap();
    assert_eq!((pending, all), (1, 20));
}

#[tokio::test]
async fn issuing_sweeps_away_every_expired_token_whoever_owns_it() {
    let (postgres, resets, account) = world().await;
    let users = SeaOrmUserRepository::new(postgres.connection.clone());
    let other = sample_account("budi@warung.id", "Warung Budi");
    users.register(&other).await.unwrap();
    let now = Utc::now();
    resets
        .issue(other.user.id(), &token(1), now, now + LIFETIME)
        .await
        .unwrap();
    issue(&resets, &account, &token(2), now).await;

    issue(&resets, &account, &token(3), now + LIFETIME).await;

    let left = password_reset::Entity::find()
        .all(&postgres.connection)
        .await
        .unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].token_hash, sha256_hex(token(3).expose()));
}
