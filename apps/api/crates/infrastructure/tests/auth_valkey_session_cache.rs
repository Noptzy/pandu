#![cfg(feature = "integration")]

#[path = "common/valkey_keys.rs"]
mod valkey_keys;

use std::time::Duration;

use chrono::{TimeDelta, Utc};
use fred::prelude::{Client, KeysInterface};
use pandu_domain::StorageError;
use pandu_domain::session::Session;
use pandu_infrastructure::auth::ValkeySessionCache;
use pandu_infrastructure::auth::session_keys::session_key;
use pandu_infrastructure::auth::valkey_session_cache::{CachedSession, SESSION_CACHE_LIFETIME};
use pandu_infrastructure::cache::valkey_link::connect_client;
use pandu_testkit::{TestValkey, start_valkey};
use uuid::Uuid;

const LIFETIME: Duration = Duration::from_mins(30);

async fn world() -> (TestValkey, Client, ValkeySessionCache) {
    let valkey = start_valkey().await.unwrap();
    let client = connect_client(&valkey.url).await.unwrap();
    let cache = ValkeySessionCache::new(client.clone());
    (valkey, client, cache)
}

fn session() -> Session {
    Session::start(Uuid::new_v4(), Uuid::new_v4(), Utc::now())
}

async fn remaining(client: &Client, digest: &str) -> i64 {
    client.pttl(session_key(digest)).await.unwrap()
}

#[tokio::test]
async fn a_filled_session_is_read_back_and_lives_ten_minutes_at_most() {
    let (_valkey, client, cache) = world().await;
    let stored = session();

    cache.fill("satu", &stored, LIFETIME).await.unwrap();

    assert_eq!(cache.read("satu").await, Ok(CachedSession::Live(stored)));
    let left = remaining(&client, "satu").await;
    assert!((500_000..=600_000).contains(&left), "{left}");
    assert_eq!(valkey_keys::all_keys(&client).await.len(), 1);
}

#[tokio::test]
async fn a_session_about_to_end_is_cached_no_longer_than_it_lives() {
    let (_valkey, client, cache) = world().await;

    cache
        .fill("satu", &session(), Duration::from_secs(30))
        .await
        .unwrap();

    assert!(remaining(&client, "satu").await <= 30_000);
}

#[tokio::test]
async fn an_unknown_session_is_unknown() {
    let (_valkey, _client, cache) = world().await;

    assert_eq!(cache.read("entah").await, Ok(CachedSession::Unknown));
}

#[tokio::test]
async fn a_revoked_session_can_neither_be_filled_nor_refreshed_back_to_life() {
    let (_valkey, client, cache) = world().await;
    let stored = session();
    cache.fill("satu", &stored, LIFETIME).await.unwrap();

    cache
        .mark_revoked(&["satu".to_owned(), "dua".to_owned()])
        .await
        .unwrap();
    for digest in ["satu", "dua"] {
        cache.fill(digest, &stored, LIFETIME).await.unwrap();
        cache.refresh(digest, &stored, LIFETIME).await.unwrap();

        assert_eq!(cache.read(digest).await, Ok(CachedSession::Revoked));
    }
    let left = remaining(&client, "satu").await;
    let longest = i64::try_from(SESSION_CACHE_LIFETIME.as_millis()).unwrap();
    assert!(left > 500_000 && left <= longest, "{left}");
}

#[tokio::test]
async fn refreshing_updates_a_cached_session_and_ignores_a_missing_one() {
    let (_valkey, _client, cache) = world().await;
    let stored = session();
    let later = stored.touched(stored.issued_at + TimeDelta::minutes(5));
    cache.fill("satu", &stored, LIFETIME).await.unwrap();

    cache.refresh("satu", &later, LIFETIME).await.unwrap();
    cache.refresh("dua", &later, LIFETIME).await.unwrap();

    assert_eq!(cache.read("satu").await, Ok(CachedSession::Live(later)));
    assert_eq!(cache.read("dua").await, Ok(CachedSession::Unknown));
}

#[tokio::test]
async fn revoking_nothing_is_fine() {
    let (_valkey, _client, cache) = world().await;

    assert_eq!(cache.mark_revoked(&[]).await, Ok(()));
}

#[tokio::test]
async fn a_damaged_payload_is_corrupt_and_never_echoed() {
    let (_valkey, client, cache) = world().await;
    client
        .set::<(), _, _>(session_key("satu"), "rahasia-rusak", None, None, false)
        .await
        .unwrap();

    let result = cache.read("satu").await;

    assert!(matches!(result, Err(StorageError::Corrupt(reason)) if !reason.contains("rahasia")));
}
