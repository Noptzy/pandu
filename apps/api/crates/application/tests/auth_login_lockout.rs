use std::time::Duration;

use pandu_application::auth::AuthError;
use pandu_domain::StorageError;
use pandu_domain::user::Email;
use pandu_testkit::auth_world::{EMAIL, login, login_command, world};
use pandu_testkit::{FakeAuthPorts, SAMPLE_PASSWORD};

const WRONG: &str = "salah-salah-salah";

fn locked(seconds: u64) -> AuthError {
    AuthError::RateLimited {
        retry_after: Duration::from_secs(seconds),
    }
}

async fn fail_times(ports: &FakeAuthPorts, email: &str, times: u32) {
    for _ in 0..times {
        let _ = login(ports).execute(login_command(email, WRONG)).await;
    }
}

#[tokio::test]
async fn four_failures_do_not_lock_the_account() {
    let ports = world();
    fail_times(&ports, EMAIL, 4).await;

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn the_fifth_failure_locks_for_one_minute_even_for_the_right_password() {
    let ports = world();
    fail_times(&ports, EMAIL, 5).await;

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert_eq!(result, Err(locked(60)));
    assert_eq!(ports.hasher.verify_calls(), 5);
}

#[tokio::test]
async fn each_failure_after_a_lock_expires_waits_longer_up_to_fifteen_minutes() {
    let ports = world();
    let email = Email::parse(EMAIL).unwrap();
    fail_times(&ports, EMAIL, 5).await;

    for expected in [60, 300, 900, 900, 900] {
        assert_eq!(
            ports.lockout.locked_for(&email),
            Some(Duration::from_secs(expected))
        );
        ports.lockout.expire_lock(&email);
        fail_times(&ports, EMAIL, 1).await;
    }
}

#[tokio::test]
async fn an_expired_lock_lets_the_right_password_in_and_resets_the_count() {
    let ports = world();
    let email = Email::parse(EMAIL).unwrap();
    fail_times(&ports, EMAIL, 6).await;
    ports.lockout.expire_lock(&email);

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert!(result.is_ok());
    assert_eq!(ports.lockout.failures(&email), 0);
    assert_eq!(ports.lockout.locked_for(&email), None);
}

#[tokio::test]
async fn an_unregistered_email_locks_exactly_like_a_registered_one() {
    let ports = world();
    fail_times(&ports, "tidak@ada.id", 5).await;

    let unknown = login(&ports)
        .execute(login_command("tidak@ada.id", WRONG))
        .await;

    assert_eq!(unknown, Err(locked(60)));
}

#[tokio::test]
async fn a_lock_only_affects_its_own_email() {
    let ports = world();
    fail_times(&ports, "tidak@ada.id", 5).await;

    let other = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert!(other.is_ok());
}

#[tokio::test]
async fn a_lockout_store_that_is_down_closes_the_door() {
    let ports = world();
    ports.lockout.fail_with(StorageError::Unavailable);

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
    assert_eq!(ports.sessions.count(), 0);
}

#[tokio::test]
async fn the_address_and_email_limits_stop_a_guessing_run() {
    let ports = world();
    ports
        .limiter
        .force_block("login-email", Duration::from_mins(5));

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert_eq!(result, Err(locked(300)));
    assert_eq!(ports.hasher.verify_calls(), 0);
    let ports = world();
    ports
        .limiter
        .force_block("login-ip", Duration::from_mins(2));

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert_eq!(result, Err(locked(120)));
    assert_eq!(ports.hasher.verify_calls(), 0);
}

#[tokio::test]
async fn busy_hashing_slots_ask_for_a_retry_and_do_not_count_as_a_failure() {
    let ports = world();
    ports
        .hasher
        .fail_with(pandu_domain::ports::HashError::Saturated);

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert_eq!(result, Err(locked(2)));
    assert_eq!(ports.lockout.failures(&Email::parse(EMAIL).unwrap()), 0);
}

#[tokio::test]
async fn a_user_store_that_is_down_is_unavailable_not_invalid_credentials() {
    let ports = world();
    ports.users.fail_next_read_with(StorageError::Unavailable);

    let result = login(&ports)
        .execute(login_command(EMAIL, SAMPLE_PASSWORD))
        .await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
}
