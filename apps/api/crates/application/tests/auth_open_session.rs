use std::time::Duration;

use pandu_application::auth::open_session::open_session;
use pandu_domain::StorageError;
use pandu_domain::ports::Clock;
use pandu_testkit::{FakeClock, FakeSessionStore, FakeTokenGenerator};
use uuid::Uuid;

#[tokio::test]
async fn stores_a_session_for_thirty_minutes_under_a_fresh_token() {
    let (sessions, tokens, clock) = (
        FakeSessionStore::default(),
        FakeTokenGenerator::default(),
        FakeClock::default(),
    );
    let (user, business) = (Uuid::new_v4(), Uuid::new_v4());

    let token = open_session(&sessions, &tokens, &clock, user, business)
        .await
        .unwrap();

    let (session, time_to_live) = sessions.get(&token).unwrap();
    assert_eq!((session.user_id, session.business_id), (user, business));
    assert_eq!(session.issued_at, clock.now());
    assert_eq!(time_to_live, Duration::from_mins(30));
}

#[tokio::test]
async fn every_session_gets_a_different_token() {
    let (sessions, tokens, clock) = (
        FakeSessionStore::default(),
        FakeTokenGenerator::default(),
        FakeClock::default(),
    );

    let first = open_session(&sessions, &tokens, &clock, Uuid::new_v4(), Uuid::new_v4())
        .await
        .unwrap();
    let second = open_session(&sessions, &tokens, &clock, Uuid::new_v4(), Uuid::new_v4())
        .await
        .unwrap();

    assert_ne!(first, second);
    assert_eq!(sessions.count(), 2);
}

#[tokio::test]
async fn a_store_that_is_down_leaves_nothing_behind() {
    let (sessions, tokens, clock) = (
        FakeSessionStore::default(),
        FakeTokenGenerator::default(),
        FakeClock::default(),
    );
    sessions.fail_with(StorageError::Unavailable);

    let result = open_session(&sessions, &tokens, &clock, Uuid::new_v4(), Uuid::new_v4()).await;

    assert_eq!(result, Err(StorageError::Unavailable));
    assert_eq!(sessions.count(), 0);
}
