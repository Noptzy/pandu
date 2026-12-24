use std::time::Duration;

use pandu_application::auth::AuthError;
use pandu_domain::StorageError;
use pandu_domain::ports::Clock;
use pandu_domain::session::Session;
use pandu_testkit::auth_world::{logout, world};
use pandu_testkit::{FakeAuthPorts, FakeTokenGenerator};
use uuid::Uuid;

fn seed(ports: &FakeAuthPorts, number: usize) -> pandu_domain::session::SessionToken {
    let token = FakeTokenGenerator::token(number);
    let session = Session::start(Uuid::new_v4(), Uuid::new_v4(), ports.clock.now());
    ports
        .sessions
        .seed(&token, session, Duration::from_mins(30));
    token
}

#[tokio::test]
async fn removes_only_the_session_that_was_presented() {
    let ports = world();
    let mine = seed(&ports, 1);
    let other = seed(&ports, 2);

    logout(&ports).execute(Some(&mine)).await.unwrap();

    assert!(ports.sessions.get(&mine).is_none());
    assert!(ports.sessions.get(&other).is_some());
}

#[tokio::test]
async fn without_a_session_there_is_nothing_to_do() {
    let ports = world();
    seed(&ports, 1);

    logout(&ports).execute(None).await.unwrap();

    assert_eq!(ports.sessions.count(), 1);
}

#[tokio::test]
async fn an_unknown_or_already_removed_session_is_not_an_error() {
    let ports = world();
    let token = seed(&ports, 1);

    logout(&ports).execute(Some(&token)).await.unwrap();
    logout(&ports).execute(Some(&token)).await.unwrap();
    logout(&ports)
        .execute(Some(&FakeTokenGenerator::token(50)))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_session_store_that_is_down_is_reported() {
    let ports = world();
    let token = seed(&ports, 1);
    ports.sessions.fail_with(StorageError::Unavailable);

    let result = logout(&ports).execute(Some(&token)).await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
}
