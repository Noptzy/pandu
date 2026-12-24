use std::time::Duration;

use pandu_application::auth::{AuthError, LoginCommand};
use pandu_domain::user::Email;
use pandu_testkit::auth_world::{EMAIL, login, login_command, world};
use pandu_testkit::{FakeAuthPorts, SAMPLE_PASSWORD};

const WRONG: &str = "salah-salah-salah";

fn from(address: &str, password: &str) -> LoginCommand {
    LoginCommand {
        client_ip: address.to_owned(),
        ..login_command(EMAIL, password)
    }
}

async fn fail_from(ports: &FakeAuthPorts, address: &str, times: u32) {
    for _ in 0..times {
        let _ = login(ports).execute(from(address, WRONG)).await;
    }
}

fn email() -> Email {
    Email::parse(EMAIL).unwrap()
}

#[tokio::test]
async fn a_stranger_locking_their_own_address_never_refuses_the_owner() {
    let ports = world();
    fail_from(&ports, "198.51.100.1", 8).await;

    let attacker = login(&ports)
        .execute(from("198.51.100.1", SAMPLE_PASSWORD))
        .await;
    let owner = login(&ports)
        .execute(from("203.0.113.7", SAMPLE_PASSWORD))
        .await;

    assert!(matches!(attacker, Err(AuthError::RateLimited { .. })));
    assert!(owner.is_ok());
}

#[tokio::test]
async fn attempts_made_while_locked_are_not_counted() {
    let ports = world();
    fail_from(&ports, "198.51.100.1", 30).await;

    assert_eq!(ports.lockout.failures(&email()), 5);
    assert_eq!(ports.lockout.account_failures(&email()), 5);
}

#[tokio::test]
async fn fifty_failures_across_addresses_lock_the_account_for_everyone() {
    let ports = world();
    for host in 0..12 {
        fail_from(&ports, &format!("198.51.100.{host}"), 4).await;
    }
    let before = login(&ports)
        .execute(from("203.0.113.1", SAMPLE_PASSWORD))
        .await;
    assert!(before.is_ok());

    fail_from(&ports, "198.51.100.200", 2).await;
    let after = login(&ports)
        .execute(from("203.0.113.7", SAMPLE_PASSWORD))
        .await;

    assert_eq!(
        after,
        Err(AuthError::RateLimited {
            retry_after: Duration::from_mins(15)
        })
    );
}

#[tokio::test]
async fn a_good_login_forgets_its_own_address_but_not_the_account_total() {
    let ports = world();
    fail_from(&ports, "198.51.100.1", 2).await;
    fail_from(&ports, "203.0.113.7", 2).await;

    login(&ports)
        .execute(from("203.0.113.7", SAMPLE_PASSWORD))
        .await
        .unwrap();

    assert_eq!(ports.lockout.failures(&email()), 2);
    assert_eq!(ports.lockout.account_failures(&email()), 4);
}

#[tokio::test]
async fn every_earlier_session_cookie_on_the_request_is_revoked() {
    let ports = world();
    let first = login(&ports)
        .execute(from("203.0.113.7", SAMPLE_PASSWORD))
        .await
        .unwrap();
    let second = login(&ports)
        .execute(from("203.0.113.7", SAMPLE_PASSWORD))
        .await
        .unwrap();

    let third = login(&ports)
        .execute(LoginCommand {
            previous_sessions: vec![first.token, second.token],
            ..from("203.0.113.7", SAMPLE_PASSWORD)
        })
        .await;

    assert!(third.is_ok());
    assert_eq!(ports.sessions.count(), 1);
}
