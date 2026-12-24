use std::time::Duration;

use chrono::TimeDelta;
use pandu_application::auth::AuthError;
use pandu_domain::StorageError;
use pandu_domain::ports::Clock;
use pandu_domain::session::Session;
use pandu_testkit::auth_world::{authenticate, world};
use pandu_testkit::{FakeAuthPorts, FakeTokenGenerator};

fn open(ports: &FakeAuthPorts) -> (pandu_domain::session::SessionToken, Session) {
    let token = FakeTokenGenerator::token(9);
    let account = &ports.users.accounts()[0];
    let session = Session::start(account.user.id(), account.business.id(), ports.clock.now());
    ports
        .sessions
        .seed(&token, session, Duration::from_mins(30));
    (token, session)
}

#[tokio::test]
async fn a_live_session_resolves_to_its_owner() {
    let ports = world();
    let (token, session) = open(&ports);

    let owner = authenticate(&ports).execute(&token).await.unwrap();

    assert_eq!(owner.user_id, session.user_id);
    assert_eq!(owner.business_id, session.business_id);
}

#[tokio::test]
async fn an_unknown_token_is_unauthenticated() {
    let ports = world();

    let result = authenticate(&ports)
        .execute(&FakeTokenGenerator::token(77))
        .await;

    assert_eq!(result, Err(AuthError::Unauthenticated));
}

#[tokio::test]
async fn idle_for_exactly_thirty_minutes_ends_the_session_and_removes_it() {
    let ports = world();
    let (token, _) = open(&ports);
    ports.clock.advance(TimeDelta::minutes(30));

    let result = authenticate(&ports).execute(&token).await;

    assert_eq!(result, Err(AuthError::Unauthenticated));
    assert!(ports.sessions.get(&token).is_none());
}

#[tokio::test]
async fn one_second_before_the_idle_limit_the_session_still_works() {
    let ports = world();
    let (token, _) = open(&ports);
    ports.clock.advance(TimeDelta::seconds(30 * 60 - 1));

    assert!(authenticate(&ports).execute(&token).await.is_ok());
}

#[tokio::test]
async fn activity_keeps_a_session_alive_until_the_twelve_hour_limit() {
    let ports = world();
    let (token, _) = open(&ports);
    for _ in 0..24 {
        ports.clock.advance(TimeDelta::minutes(29));
        assert!(authenticate(&ports).execute(&token).await.is_ok());
    }
    ports.clock.advance(TimeDelta::minutes(29));

    let result = authenticate(&ports).execute(&token).await;

    assert_eq!(result, Err(AuthError::Unauthenticated));
    assert!(ports.sessions.get(&token).is_none());
}

#[tokio::test]
async fn the_absolute_limit_holds_to_the_second() {
    let ports = world();
    let (token, session) = open(&ports);
    ports.sessions.seed(
        &token,
        Session {
            last_active_at: ports.clock.now() + TimeDelta::hours(12) - TimeDelta::seconds(5),
            ..session
        },
        Duration::from_mins(30),
    );
    ports
        .clock
        .advance(TimeDelta::hours(12) - TimeDelta::seconds(1));
    assert!(authenticate(&ports).execute(&token).await.is_ok());
    ports.clock.advance(TimeDelta::seconds(1));

    let result = authenticate(&ports).execute(&token).await;

    assert_eq!(result, Err(AuthError::Unauthenticated));
}

#[tokio::test]
async fn activity_is_recorded_at_most_once_a_minute() {
    let ports = world();
    let (token, _) = open(&ports);

    ports.clock.advance(TimeDelta::seconds(59));
    authenticate(&ports).execute(&token).await.unwrap();
    assert_eq!(ports.sessions.touch_lifetimes(), Vec::<Duration>::new());

    ports.clock.advance(TimeDelta::seconds(1));
    authenticate(&ports).execute(&token).await.unwrap();
    assert_eq!(
        ports.sessions.touch_lifetimes(),
        vec![Duration::from_mins(30)]
    );
    let (stored, _) = ports.sessions.get(&token).unwrap();
    assert_eq!(stored.last_active_at, ports.clock.now());

    ports.clock.advance(TimeDelta::seconds(30));
    authenticate(&ports).execute(&token).await.unwrap();
    assert_eq!(ports.sessions.touch_lifetimes().len(), 1);
}

#[tokio::test]
async fn near_the_absolute_limit_the_stored_lifetime_shrinks_to_what_is_left() {
    let ports = world();
    let (token, session) = open(&ports);
    ports.sessions.seed(
        &token,
        Session {
            issued_at: ports.clock.now() - TimeDelta::hours(11) - TimeDelta::minutes(50),
            last_active_at: ports.clock.now() - TimeDelta::minutes(5),
            ..session
        },
        Duration::from_mins(30),
    );

    authenticate(&ports).execute(&token).await.unwrap();

    assert_eq!(
        ports.sessions.touch_lifetimes(),
        vec![Duration::from_mins(10)]
    );
}

#[tokio::test]
async fn a_session_store_that_is_down_is_unavailable() {
    let ports = world();
    let (token, _) = open(&ports);
    ports.sessions.fail_with(StorageError::Unavailable);

    let result = authenticate(&ports).execute(&token).await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
}
