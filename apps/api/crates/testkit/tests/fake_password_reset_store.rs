use chrono::{TimeDelta, Utc};
use pandu_domain::StorageError;
use pandu_domain::user::PasswordResetRepository;
use pandu_testkit::{
    FakeEmailOutbox, FakePasswordHasher, FakePasswordResetStore, FakeTokenGenerator, FakeUserStore,
    sample_account,
};

fn notice() -> uuid::Uuid {
    uuid::Uuid::now_v7()
}

fn store() -> (FakePasswordResetStore, FakeUserStore, uuid::Uuid) {
    let account = sample_account("rani@kopi.id", "Kopi Senja");
    let users = FakeUserStore::default().with_account(account.clone());
    (
        FakePasswordResetStore::new(users.clone(), FakeEmailOutbox::default()),
        users,
        account.user.id(),
    )
}

#[tokio::test]
async fn an_issued_token_is_pending_until_it_expires() {
    let (store, _, user_id) = store();
    let now = Utc::now();
    let token = FakeTokenGenerator::reset(1);
    store
        .issue(user_id, &token, now, now + TimeDelta::minutes(30))
        .await
        .unwrap();

    let early = store.find_pending(&token, now).await.unwrap();
    let last_second = store
        .find_pending(&token, now + TimeDelta::minutes(30) - TimeDelta::seconds(1))
        .await
        .unwrap();
    let expired = store
        .find_pending(&token, now + TimeDelta::minutes(30))
        .await
        .unwrap();

    assert_eq!(early, Some(user_id));
    assert_eq!(last_second, Some(user_id));
    assert_eq!(expired, None);
}

#[tokio::test]
async fn issuing_a_new_token_cancels_the_users_unused_ones() {
    let (store, _, user_id) = store();
    let now = Utc::now();
    let first = FakeTokenGenerator::reset(1);
    let second = FakeTokenGenerator::reset(2);

    store
        .issue(user_id, &first, now, now + TimeDelta::minutes(30))
        .await
        .unwrap();
    store
        .issue(user_id, &second, now, now + TimeDelta::minutes(30))
        .await
        .unwrap();

    assert_eq!(store.find_pending(&first, now).await.unwrap(), None);
    assert_eq!(
        store.find_pending(&second, now).await.unwrap(),
        Some(user_id)
    );
    assert_eq!(store.rows_for(user_id), 2);
    assert_eq!(store.pending_for(user_id), 1);
}

#[tokio::test]
async fn redeeming_marks_the_token_used_and_changes_the_password_once() {
    let (store, users, user_id) = store();
    let now = Utc::now();
    let token = FakeTokenGenerator::reset(1);
    store
        .issue(user_id, &token, now, now + TimeDelta::minutes(30))
        .await
        .unwrap();
    let hash = FakePasswordHasher::hash_of("sandi-yang-baru");

    let first = store.redeem(&token, &hash, notice(), now).await.unwrap();
    let second = store
        .redeem(
            &token,
            &FakePasswordHasher::hash_of("lain-lagi-ya"),
            notice(),
            now,
        )
        .await
        .unwrap();

    assert_eq!(first, Some(user_id));
    assert_eq!(second, None);
    assert_eq!(*users.accounts()[0].user.password_hash(), hash);
    assert_eq!(store.used_at(&token), Some(now));
}

#[tokio::test]
async fn an_unknown_or_expired_token_redeems_nothing() {
    let (store, users, user_id) = store();
    let now = Utc::now();
    let token = FakeTokenGenerator::reset(1);
    store
        .issue(user_id, &token, now, now + TimeDelta::minutes(30))
        .await
        .unwrap();
    let before = users.accounts()[0].user.password_hash().clone();
    let hash = FakePasswordHasher::hash_of("sandi-yang-baru");

    let unknown = store
        .redeem(&FakeTokenGenerator::reset(9), &hash, notice(), now)
        .await
        .unwrap();
    let late = store
        .redeem(&token, &hash, notice(), now + TimeDelta::minutes(31))
        .await
        .unwrap();

    assert_eq!((unknown, late), (None, None));
    assert_eq!(*users.accounts()[0].user.password_hash(), before);
    assert_eq!(store.used_at(&token), None);
}

#[tokio::test]
async fn an_injected_failure_hits_one_call_only() {
    let (store, _, user_id) = store();
    let now = Utc::now();
    let token = FakeTokenGenerator::reset(1);
    store.fail_next_with(StorageError::Unavailable);

    let failed = store
        .issue(user_id, &token, now, now + TimeDelta::minutes(30))
        .await;
    let worked = store
        .issue(user_id, &token, now, now + TimeDelta::minutes(30))
        .await;

    assert_eq!(failed, Err(StorageError::Unavailable));
    assert_eq!(worked, Ok(()));
    assert_eq!(store.expires_at(&token), Some(now + TimeDelta::minutes(30)));
}
