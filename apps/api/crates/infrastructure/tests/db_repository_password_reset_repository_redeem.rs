#![cfg(feature = "integration")]

use chrono::{DateTime, TimeDelta, Utc};
use pandu_domain::ports::{EmailOutbox, EmailRequest};
use pandu_domain::user::{Account, PasswordResetRepository, ResetToken, UserRepository};
use pandu_infrastructure::db::entities::user;
use pandu_infrastructure::db::repository::{
    SeaOrmEmailOutbox, SeaOrmPasswordResetRepository, SeaOrmUserRepository,
};
use pandu_testkit::{
    FakePasswordHasher, FakeTokenGenerator, TestPostgres, sample_account, start_postgres,
};
use sea_orm::EntityTrait;
use uuid::Uuid;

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
async fn redeeming_changes_the_password_marks_the_token_used_and_works_once() {
    let (postgres, resets, account) = world().await;
    let now = Utc::now();
    issue(&resets, &account, &token(1), now).await;
    let new_hash = FakePasswordHasher::hash_of("sandi-yang-baru-sekali");

    let first = resets
        .redeem(&token(1), &new_hash, Uuid::now_v7(), now)
        .await
        .unwrap();
    let second = resets
        .redeem(
            &token(1),
            &FakePasswordHasher::hash_of("sandi-lain-lagi-ya"),
            Uuid::now_v7(),
            now,
        )
        .await
        .unwrap();

    assert_eq!(first, Some(account.user.id()));
    assert_eq!(second, None);
    let stored = user::Entity::find_by_id(account.user.id())
        .one(&postgres.connection)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.password_hash, new_hash.as_str());
    assert!(stored.updated_at.with_timezone(&Utc) - now < TimeDelta::seconds(1));
    assert_eq!(resets.find_pending(&token(1), now).await.unwrap(), None);
    let notices = SeaOrmEmailOutbox::new(postgres.connection.clone());
    let queued = notices.claim(now, now + LIFETIME).await.unwrap().unwrap();
    assert_eq!(
        queued.request,
        EmailRequest::PasswordChanged {
            user_id: account.user.id()
        }
    );
    assert_eq!(notices.claim(now, now + LIFETIME).await.unwrap(), None);
}

#[tokio::test]
async fn redeeming_an_expired_or_unknown_token_changes_nothing() {
    let (postgres, resets, account) = world().await;
    let now = Utc::now();
    issue(&resets, &account, &token(1), now).await;
    let new_hash = FakePasswordHasher::hash_of("sandi-yang-baru-sekali");

    let late = resets
        .redeem(&token(1), &new_hash, Uuid::now_v7(), now + LIFETIME)
        .await
        .unwrap();
    let unknown = resets
        .redeem(&token(9), &new_hash, Uuid::now_v7(), now)
        .await
        .unwrap();

    assert_eq!((late, unknown), (None, None));
    let stored = user::Entity::find_by_id(account.user.id())
        .one(&postgres.connection)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.password_hash, account.user.password_hash().as_str());
    assert_eq!(
        resets.find_pending(&token(1), now).await.unwrap(),
        Some(account.user.id())
    );
}

#[tokio::test]
async fn a_cancelled_token_cannot_be_redeemed() {
    let (_postgres, resets, account) = world().await;
    let now = Utc::now();
    issue(&resets, &account, &token(1), now).await;
    issue(&resets, &account, &token(2), now).await;

    let outcome = resets
        .redeem(
            &token(1),
            &FakePasswordHasher::hash_of("sandi-yang-baru-sekali"),
            Uuid::now_v7(),
            now,
        )
        .await
        .unwrap();

    assert_eq!(outcome, None);
}

#[tokio::test]
async fn twenty_simultaneous_redemptions_of_one_token_succeed_exactly_once() {
    let (_postgres, resets, account) = world().await;
    let now = Utc::now();
    issue(&resets, &account, &token(1), now).await;
    let mut tasks = Vec::new();
    for index in 0..20 {
        let resets = resets.clone();
        tasks.push(tokio::spawn(async move {
            let hash = FakePasswordHasher::hash_of(&format!("sandi-nomor-{index:02}-baru"));
            resets.redeem(&token(1), &hash, Uuid::now_v7(), now).await
        }));
    }

    let mut winners = 0;
    for task in tasks {
        if task.await.unwrap().unwrap().is_some() {
            winners += 1;
        }
    }

    assert_eq!(winners, 1);
}

#[tokio::test]
async fn issuing_for_an_unknown_user_is_a_storage_error() {
    let (_postgres, resets, _) = world().await;
    let now = Utc::now();

    let outcome = resets
        .issue(Uuid::new_v4(), &token(1), now, now + LIFETIME)
        .await;

    assert!(outcome.is_err());
}

#[tokio::test]
async fn a_token_dies_with_its_user() {
    let (postgres, resets, account) = world().await;
    let now = Utc::now();
    issue(&resets, &account, &token(1), now).await;

    user::Entity::delete_by_id(account.user.id())
        .exec(&postgres.connection)
        .await
        .unwrap();

    assert_eq!(resets.find_pending(&token(1), now).await.unwrap(), None);
    assert_eq!(
        resets
            .redeem(
                &token(1),
                &FakePasswordHasher::hash_of("sandi-yang-baru-sekali"),
                Uuid::now_v7(),
                now
            )
            .await
            .unwrap(),
        None
    );
}
