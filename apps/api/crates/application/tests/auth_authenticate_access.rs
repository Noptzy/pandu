use std::time::Duration;

use chrono::TimeDelta;
use pandu_application::auth::AuthError;
use pandu_domain::StorageError;
use pandu_domain::ports::Clock;
use pandu_domain::session::{Session, SessionToken};
use pandu_testkit::auth_world::{authenticate, world};
use pandu_testkit::{FakeAuthPorts, FakeTokenGenerator};
use uuid::Uuid;

fn seed(ports: &FakeAuthPorts, user_id: Uuid, business_id: Uuid) -> SessionToken {
    let token = FakeTokenGenerator::token(9);
    let session = Session::start(user_id, business_id, ports.clock.now());
    ports
        .sessions
        .seed(&token, session, Duration::from_mins(30));
    token
}

fn open(ports: &FakeAuthPorts) -> SessionToken {
    let account = &ports.users.accounts()[0];
    seed(ports, account.user.id(), account.business.id())
}

#[tokio::test]
async fn looking_around_never_extends_the_session() {
    let ports = world();
    let token = open(&ports);
    for _ in 0..3 {
        ports.clock.advance(TimeDelta::minutes(9));
        authenticate(&ports).peek(&token).await.unwrap();
    }

    assert_eq!(ports.sessions.touch_lifetimes(), Vec::<Duration>::new());

    ports.clock.advance(TimeDelta::minutes(3));
    let result = authenticate(&ports).peek(&token).await;
    assert_eq!(result, Err(AuthError::Unauthenticated));
    assert!(ports.sessions.get(&token).is_none());
}

#[tokio::test]
async fn a_session_of_a_deleted_account_is_dead_and_removed() {
    let ports = world();
    for extending in [true, false] {
        let token = seed(&ports, Uuid::new_v4(), Uuid::new_v4());
        let use_case = authenticate(&ports);

        let result = if extending {
            use_case.execute(&token).await
        } else {
            use_case.peek(&token).await
        };

        assert_eq!(result, Err(AuthError::Unauthenticated));
        assert!(ports.sessions.get(&token).is_none());
    }
}

#[tokio::test]
async fn a_user_store_that_is_down_is_unavailable_and_keeps_the_session() {
    let ports = world();
    let token = open(&ports);
    ports.users.fail_next_read_with(StorageError::Unavailable);

    let result = authenticate(&ports).execute(&token).await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
    assert!(ports.sessions.get(&token).is_some());
}
