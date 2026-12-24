use std::time::Duration;

use pandu_domain::StorageError;
use pandu_domain::ports::{FailureCounts, LockScope, LoginLockout};
use pandu_domain::user::Email;
use pandu_testkit::FakeLoginLockout;

const MEMORY: Duration = Duration::from_hours(1);
const HOME: &str = "203.0.113.1";
const AWAY: &str = "203.0.113.2";

fn email(text: &str) -> Email {
    Email::parse(text).unwrap()
}

#[tokio::test]
async fn counts_failures_per_address_and_per_account_ignoring_case() {
    let lockout = FakeLoginLockout::default();

    for (address, client, account) in [(HOME, 1, 1), (HOME, 2, 2), (AWAY, 1, 3)] {
        let counts = lockout
            .record_failure(&email("A@kopi.id"), address, MEMORY)
            .await
            .unwrap();
        assert_eq!(counts, FailureCounts { client, account });
    }

    assert_eq!(lockout.failures(&email("a@kopi.id")), 3);
    assert_eq!(lockout.account_failures(&email("a@KOPI.id")), 3);
    assert_eq!(lockout.failures(&email("b@kopi.id")), 0);
}

#[tokio::test]
async fn a_client_lock_binds_one_address_and_an_account_lock_binds_all() {
    let lockout = FakeLoginLockout::default();
    let target = email("a@kopi.id");
    let minute = Duration::from_mins(1);

    lockout
        .lock(&target, LockScope::Client(HOME), minute)
        .await
        .unwrap();
    assert_eq!(
        lockout.remaining(&target, HOME).await.unwrap(),
        Some(minute)
    );
    assert_eq!(lockout.remaining(&target, AWAY).await.unwrap(), None);
    assert_eq!(
        lockout.record_failure(&target, HOME, MEMORY).await.unwrap(),
        FailureCounts::default()
    );

    lockout
        .lock(&target, LockScope::Account, minute)
        .await
        .unwrap();
    assert_eq!(
        lockout.remaining(&target, AWAY).await.unwrap(),
        Some(minute)
    );
}

#[tokio::test]
async fn a_shorter_lock_never_replaces_a_longer_one() {
    let lockout = FakeLoginLockout::default();
    let target = email("a@kopi.id");
    let long = Duration::from_mins(5);

    for duration in [long, Duration::from_mins(1)] {
        lockout
            .lock(&target, LockScope::Client(HOME), duration)
            .await
            .unwrap();
    }

    assert_eq!(lockout.locked_for(&target), Some(long));
}

#[tokio::test]
async fn forgiving_clears_one_address_and_clearing_forgets_the_account() {
    let lockout = FakeLoginLockout::default();
    let target = email("a@kopi.id");
    for address in [HOME, AWAY] {
        lockout
            .record_failure(&target, address, MEMORY)
            .await
            .unwrap();
    }

    lockout.forgive(&target, HOME).await.unwrap();
    assert_eq!(lockout.failures(&target), 1);
    assert_eq!(lockout.account_failures(&target), 2);

    lockout.clear(&target).await.unwrap();
    assert_eq!(lockout.failures(&target), 0);
    assert_eq!(lockout.account_failures(&target), 0);
}

#[tokio::test]
async fn an_injected_failure_hits_every_operation() {
    let lockout = FakeLoginLockout::default();
    let target = email("a@kopi.id");
    lockout.fail_with(StorageError::Unavailable);

    assert!(lockout.remaining(&target, HOME).await.is_err());
    assert!(lockout.record_failure(&target, HOME, MEMORY).await.is_err());
    assert!(
        lockout
            .lock(&target, LockScope::Account, MEMORY)
            .await
            .is_err()
    );
    assert!(lockout.forgive(&target, HOME).await.is_err());
    assert!(lockout.clear(&target).await.is_err());
}
