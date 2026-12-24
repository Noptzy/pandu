use std::time::Duration;

use chrono::TimeDelta;
use pandu_domain::StorageError;
use pandu_domain::ports::Clock;
use pandu_domain::session::{Session, SessionStore};
use pandu_testkit::{FakeClock, FakeSessionStore, FakeTokenGenerator};
use uuid::Uuid;

const LIFETIME: Duration = Duration::from_mins(30);

fn session(user: Uuid) -> Session {
    Session::start(user, Uuid::new_v4(), FakeClock::default().now())
}

#[tokio::test]
async fn stores_finds_and_removes_sessions() {
    let store = FakeSessionStore::default();
    let token = FakeTokenGenerator::token(1);
    let stored = session(Uuid::new_v4());

    store.create(&token, &stored, LIFETIME).await.unwrap();

    assert_eq!(store.find(&token).await.unwrap(), Some(stored));
    assert_eq!(store.get(&token), Some((stored, LIFETIME)));
    store.revoke(&token).await.unwrap();
    assert_eq!(store.find(&token).await.unwrap(), None);
    store.revoke(&token).await.unwrap();
}

#[tokio::test]
async fn touching_moves_activity_and_records_the_lifetime() {
    let store = FakeSessionStore::default();
    let token = FakeTokenGenerator::token(1);
    let stored = session(Uuid::new_v4());
    store.create(&token, &stored, LIFETIME).await.unwrap();
    let later = stored.issued_at + TimeDelta::minutes(5);

    store
        .touch(&token, later, Duration::from_mins(10))
        .await
        .unwrap();

    let (touched, lifetime) = store.get(&token).unwrap();
    assert_eq!(touched.last_active_at, later);
    assert_eq!(lifetime, Duration::from_mins(10));
    assert_eq!(store.touch_lifetimes(), vec![Duration::from_mins(10)]);
}

#[tokio::test]
async fn touching_an_unknown_token_creates_nothing() {
    let store = FakeSessionStore::default();

    store
        .touch(
            &FakeTokenGenerator::token(9),
            session(Uuid::new_v4()).issued_at,
            LIFETIME,
        )
        .await
        .unwrap();

    assert_eq!(store.count(), 0);
}

#[tokio::test]
async fn revoking_all_removes_every_session_of_one_user_only() {
    let store = FakeSessionStore::default();
    let (mine, other) = (Uuid::new_v4(), Uuid::new_v4());
    for (number, user) in [(1, mine), (2, mine), (3, other)] {
        store
            .create(&FakeTokenGenerator::token(number), &session(user), LIFETIME)
            .await
            .unwrap();
    }

    store.revoke_all(mine).await.unwrap();

    assert_eq!(store.count(), 1);
    assert!(store.get(&FakeTokenGenerator::token(3)).is_some());
}

#[tokio::test]
async fn an_injected_failure_hits_every_operation() {
    let store = FakeSessionStore::default();
    let token = FakeTokenGenerator::token(1);
    store.fail_with(StorageError::Unavailable);

    assert!(
        store
            .create(&token, &session(Uuid::new_v4()), LIFETIME)
            .await
            .is_err()
    );
    assert!(store.find(&token).await.is_err());
    assert!(
        store
            .touch(&token, session(Uuid::new_v4()).issued_at, LIFETIME)
            .await
            .is_err()
    );
    assert!(store.revoke(&token).await.is_err());
    assert!(store.revoke_all(Uuid::new_v4()).await.is_err());
    assert_eq!(store.count(), 0);
}
