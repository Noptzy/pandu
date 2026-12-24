#![cfg(feature = "integration")]

#[path = "common/lockout.rs"]
mod lockout_world;
#[path = "common/valkey_keys.rs"]
mod valkey_keys;

use std::time::{Duration, Instant};

use fred::prelude::KeysInterface;
use lockout_world::{HOME, MEMORY, STRANGER, counts, email, fail, world};
use pandu_domain::StorageError;
use pandu_domain::ports::{LockScope, LoginLockout};
use pandu_infrastructure::auth::lockout_keys::{account_failures_key, client_failures_key};

#[tokio::test]
async fn counts_per_address_and_per_account_ignoring_email_case() {
    let (_valkey, _client, lockout) = world().await;

    assert_eq!(fail(&lockout, "A@kopi.id", HOME).await, counts(1, 1));
    assert_eq!(fail(&lockout, "a@KOPI.id", HOME).await, counts(2, 2));
    assert_eq!(fail(&lockout, "a@kopi.id", STRANGER).await, counts(1, 3));
    assert_eq!(fail(&lockout, "b@kopi.id", HOME).await, counts(1, 1));
}

#[tokio::test]
async fn later_failures_never_push_the_counting_window_further_out() {
    let (_valkey, client, lockout) = world().await;
    let target = email("a@kopi.id");
    fail(&lockout, "a@kopi.id", HOME).await;
    tokio::time::sleep(Duration::from_millis(1200)).await;
    fail(&lockout, "a@kopi.id", HOME).await;

    for key in [
        client_failures_key(&target, HOME),
        account_failures_key(&target),
    ] {
        let left: i64 = client.pttl(key).await.unwrap();
        assert!(left > 3_500_000 && left <= 3_599_000, "{left}");
    }
}

#[tokio::test]
async fn twenty_simultaneous_failures_are_all_counted_exactly_once() {
    let (_valkey, _client, lockout) = world().await;
    let mut tasks = Vec::new();
    for _ in 0..20 {
        let lockout = lockout.clone();
        tasks.push(tokio::spawn(async move {
            fail(&lockout, "a@kopi.id", HOME).await
        }));
    }

    let mut seen = Vec::new();
    for task in tasks {
        seen.push(task.await.unwrap().client);
    }
    seen.sort_unstable();

    assert_eq!(seen, (1..=20).collect::<Vec<u32>>());
}

#[tokio::test]
async fn a_client_lock_leaves_other_clients_free_and_nothing_counts_while_locked() {
    let (_valkey, _client, lockout) = world().await;
    let target = email("a@kopi.id");
    lockout
        .lock(&target, LockScope::Client(STRANGER), Duration::from_mins(1))
        .await
        .unwrap();

    let blocked = lockout.remaining(&target, STRANGER).await.unwrap().unwrap();
    assert!(blocked > Duration::from_secs(55) && blocked <= Duration::from_mins(1));
    assert_eq!(lockout.remaining(&target, HOME).await.unwrap(), None);
    assert_eq!(fail(&lockout, "a@kopi.id", STRANGER).await, counts(0, 0));
    assert_eq!(fail(&lockout, "a@kopi.id", HOME).await, counts(1, 1));
}

#[tokio::test]
async fn an_account_lock_holds_every_client_and_stops_the_counting() {
    let (_valkey, _client, lockout) = world().await;
    let target = email("a@kopi.id");
    lockout
        .lock(&target, LockScope::Account, Duration::from_mins(15))
        .await
        .unwrap();

    for client in [HOME, STRANGER] {
        assert!(lockout.remaining(&target, client).await.unwrap().is_some());
    }
    assert_eq!(fail(&lockout, "a@kopi.id", HOME).await, counts(0, 0));
}

#[tokio::test]
async fn a_shorter_lock_never_cuts_a_longer_one_and_locks_end_by_themselves() {
    let (_valkey, _client, lockout) = world().await;
    let target = email("a@kopi.id");
    let scope = LockScope::Client(HOME);
    lockout
        .lock(&target, scope, Duration::from_mins(5))
        .await
        .unwrap();
    lockout
        .lock(&target, scope, Duration::from_millis(300))
        .await
        .unwrap();
    let left = lockout.remaining(&target, HOME).await.unwrap().unwrap();
    assert!(left > Duration::from_mins(4), "{left:?}");

    let other = email("b@kopi.id");
    lockout
        .lock(&other, scope, Duration::from_millis(300))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(lockout.remaining(&other, HOME).await.unwrap(), None);
}

#[tokio::test]
async fn forgiving_one_client_keeps_the_others_and_the_account_total() {
    let (_valkey, _client, lockout) = world().await;
    let target = email("a@kopi.id");
    fail(&lockout, "a@kopi.id", HOME).await;
    fail(&lockout, "a@kopi.id", STRANGER).await;
    lockout
        .lock(&target, LockScope::Client(HOME), Duration::from_mins(1))
        .await
        .unwrap();

    lockout.forgive(&target, HOME).await.unwrap();

    assert_eq!(lockout.remaining(&target, HOME).await.unwrap(), None);
    assert_eq!(fail(&lockout, "a@kopi.id", HOME).await, counts(1, 3));
    assert_eq!(fail(&lockout, "a@kopi.id", STRANGER).await, counts(2, 4));
}

#[tokio::test]
async fn clearing_forgets_every_client_and_the_account_lock() {
    let (_valkey, client, lockout) = world().await;
    let target = email("a@kopi.id");
    fail(&lockout, "a@kopi.id", HOME).await;
    fail(&lockout, "a@kopi.id", STRANGER).await;
    for scope in [LockScope::Client(STRANGER), LockScope::Account] {
        lockout
            .lock(&target, scope, Duration::from_mins(1))
            .await
            .unwrap();
    }

    lockout.clear(&target).await.unwrap();
    lockout.clear(&email("lain@kopi.id")).await.unwrap();

    assert_eq!(valkey_keys::all_keys(&client).await, Vec::<String>::new());
    assert_eq!(fail(&lockout, "a@kopi.id", STRANGER).await, counts(1, 1));
}

#[tokio::test]
async fn a_valkey_that_stops_gives_unavailable_quickly() {
    let (valkey, _client, lockout) = world().await;
    valkey.stop().await.unwrap();
    let target = email("a@kopi.id");

    let started = Instant::now();
    let outcomes = [
        lockout.remaining(&target, HOME).await.map(|_| ()),
        lockout
            .record_failure(&target, HOME, MEMORY)
            .await
            .map(|_| ()),
        lockout.lock(&target, LockScope::Account, MEMORY).await,
        lockout.forgive(&target, HOME).await,
        lockout.clear(&target).await,
    ];

    for outcome in outcomes {
        assert_eq!(outcome, Err(StorageError::Unavailable));
    }
    assert!(started.elapsed() < Duration::from_secs(5));
}
