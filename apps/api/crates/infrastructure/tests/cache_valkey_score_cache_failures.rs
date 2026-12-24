#![cfg(feature = "integration")]

#[path = "common/score_cache.rs"]
mod score_cache;

use std::time::{Duration, Instant};

use fred::prelude::KeysInterface;
use pandu_application::area::ListAreasUseCase;
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::ports::ScoreCache;
use pandu_infrastructure::cache::{SCORE_CACHE_TTL, cache_key};
use pandu_testkit::{FakeAreaRepository, thirty_area_records};
use score_cache::{board, cache_with, raw_client};

const GIVE_UP_WITHIN: Duration = Duration::from_secs(8);

#[tokio::test]
async fn garbage_under_the_key_is_corrupt_not_a_panic() {
    let (valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
    raw_client(&valkey)
        .await
        .set::<(), _, _>(cache_key(Profile::Coffee), "{bukan json", None, None, false)
        .await
        .expect("garbage is written");
    let result = cache.get(Profile::Coffee).await;
    assert!(matches!(result, Err(StorageError::Corrupt(_))));
    cache
        .put(Profile::Coffee, &board(Profile::Coffee))
        .await
        .expect("overwrites");
    assert!(cache.get(Profile::Coffee).await.expect("reads").is_some());
}

#[tokio::test]
async fn a_valkey_that_dies_gives_errors_quickly_not_a_panic_or_a_hang() {
    let (valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
    cache
        .put(Profile::Coffee, &board(Profile::Coffee))
        .await
        .expect("stores");
    valkey.stop().await.expect("container stops");
    let started = Instant::now();
    assert_eq!(
        cache.get(Profile::Coffee).await,
        Err(StorageError::Unavailable)
    );
    assert_eq!(
        cache.put(Profile::Eatery, &board(Profile::Eatery)).await,
        Err(StorageError::Unavailable)
    );
    assert!(started.elapsed() < GIVE_UP_WITHIN);
}

#[tokio::test]
async fn the_second_list_is_served_from_valkey_without_the_repository() {
    let (_valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
    let repository =
        FakeAreaRepository::default().with_records(Profile::Coffee, thirty_area_records());
    let use_case = ListAreasUseCase::new(repository.clone(), cache);
    let first = use_case.execute("coffee").await.expect("first call");
    let second = use_case.execute("coffee").await.expect("second call");
    assert_eq!(first, second);
    assert_eq!(repository.list_calls(), 1);
}

#[tokio::test]
async fn the_list_still_works_when_valkey_is_gone() {
    let (valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
    valkey.stop().await.expect("container stops");
    let repository =
        FakeAreaRepository::default().with_records(Profile::Coffee, thirty_area_records());
    let use_case = ListAreasUseCase::new(repository.clone(), cache);
    assert_eq!(use_case.execute("coffee").await.expect("lists").len(), 30);
    assert_eq!(use_case.execute("coffee").await.expect("lists").len(), 30);
    assert_eq!(repository.list_calls(), 2);
}

#[tokio::test]
async fn an_entry_stored_under_an_older_version_is_never_read() {
    let (valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
    raw_client(&valkey)
        .await
        .set::<(), _, _>("pandu:scores:v1:coffee", "[]", None, None, false)
        .await
        .expect("old entry is written");
    assert_eq!(cache.get(Profile::Coffee).await, Ok(None));
}
