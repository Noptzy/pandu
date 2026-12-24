use std::net::TcpListener;
use std::time::{Duration, Instant};

use pandu_domain::StorageError;
use pandu_domain::area::{FactorKey, Profile, ProfileWeights};
use pandu_infrastructure::cache::{SCORE_CACHE_TTL, ValkeyScoreCache, cache_key};

#[cfg(feature = "integration")]
#[path = "common/score_cache.rs"]
mod score_cache;

const GIVE_UP_WITHIN: Duration = Duration::from_secs(8);

fn closed_port_url() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port exists");
    let port = listener.local_addr().expect("address is known").port();
    drop(listener);
    format!("redis://127.0.0.1:{port}")
}

#[test]
fn the_default_ttl_is_ten_minutes() {
    assert_eq!(SCORE_CACHE_TTL, Duration::from_mins(10));
}

#[test]
fn every_profile_has_its_own_versioned_key() {
    let coffee = cache_key(Profile::Coffee);
    let eatery = cache_key(Profile::Eatery);
    assert!(coffee.starts_with("pandu:scores:v1:coffee:"), "{coffee}");
    assert!(eatery.starts_with("pandu:scores:v1:eatery:"), "{eatery}");
}

#[test]
fn the_key_changes_with_the_scoring_weights() {
    for profile in [Profile::Coffee, Profile::Eatery] {
        let weights = ProfileWeights::default_for(profile);
        let version = FactorKey::ALL
            .map(|key| weights.get(key).to_string())
            .join("-");
        assert!(cache_key(profile).ends_with(&format!(":{version}")));
    }
}

#[tokio::test]
async fn connecting_to_a_closed_port_is_an_error_not_a_hang() {
    let started = Instant::now();
    let result = ValkeyScoreCache::connect(&closed_port_url(), SCORE_CACHE_TTL).await;
    assert!(matches!(result, Err(StorageError::Unavailable)));
    assert!(started.elapsed() < GIVE_UP_WITHIN);
}

#[tokio::test]
async fn an_address_that_is_not_a_url_is_an_error() {
    for url in ["", "bukan url", "redis://:::"] {
        let result = ValkeyScoreCache::connect(url, SCORE_CACHE_TTL).await;
        assert!(matches!(result, Err(StorageError::Unavailable)), "{url:?}");
    }
}

#[cfg(feature = "integration")]
mod with_valkey {
    use std::time::Duration;

    use fred::prelude::{ClientLike, KeysInterface};
    use pandu_domain::{area::ScoredArea, ports::ScoreCache};
    use pandu_infrastructure::cache::valkey_link::{
        COMMAND_TIMEOUT, MAX_BUFFERED_COMMANDS, connect_client, ping,
    };

    use super::score_cache::{board, cache_with, raw_client};
    use super::*;

    const SHORT_TTL: Duration = Duration::from_secs(2);
    const EXPIRY_DEADLINE: Duration = Duration::from_secs(10);
    const POLL: Duration = Duration::from_millis(20);

    async fn wait_until_expired(cache: &ValkeyScoreCache) -> Option<Vec<ScoredArea>> {
        let started = Instant::now();
        loop {
            let found = cache.get(Profile::Coffee).await.expect("reads");
            if found.is_none() || started.elapsed() > EXPIRY_DEADLINE {
                return found;
            }
            tokio::time::sleep(POLL).await;
        }
    }

    #[tokio::test]
    async fn a_miss_answers_none() {
        let (_valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
        assert_eq!(cache.get(Profile::Coffee).await, Ok(None));
    }

    #[tokio::test]
    async fn a_stored_board_comes_back_unchanged() {
        let (_valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
        cache
            .put(Profile::Coffee, &board(Profile::Coffee))
            .await
            .expect("stores");
        assert_eq!(
            cache.get(Profile::Coffee).await,
            Ok(Some(board(Profile::Coffee)))
        );
    }

    #[tokio::test]
    async fn profiles_never_see_each_other() {
        let (_valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
        cache
            .put(Profile::Coffee, &board(Profile::Coffee))
            .await
            .expect("stores");
        assert_eq!(cache.get(Profile::Eatery).await, Ok(None));
    }

    #[tokio::test]
    async fn a_second_put_replaces_the_first() {
        let (_valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
        let full = board(Profile::Coffee);
        cache.put(Profile::Coffee, &full).await.expect("first put");
        cache
            .put(Profile::Coffee, &full[..3])
            .await
            .expect("second put");
        assert_eq!(
            cache.get(Profile::Coffee).await,
            Ok(Some(full[..3].to_vec()))
        );
    }

    #[tokio::test]
    async fn an_empty_board_is_stored_as_an_empty_board() {
        let (_valkey, cache) = cache_with(SCORE_CACHE_TTL).await;
        cache.put(Profile::Coffee, &[]).await.expect("stores");
        assert_eq!(cache.get(Profile::Coffee).await, Ok(Some(Vec::new())));
    }

    #[tokio::test]
    async fn an_entry_expires_after_its_ttl() {
        let (valkey, cache) = cache_with(SHORT_TTL).await;
        cache
            .put(Profile::Coffee, &board(Profile::Coffee))
            .await
            .expect("stores");
        let remaining: i64 = raw_client(&valkey)
            .await
            .pttl(cache_key(Profile::Coffee))
            .await
            .expect("pttl reads");
        assert!((1..=2_000).contains(&remaining), "{remaining}");
        assert_eq!(wait_until_expired(&cache).await, None);
    }

    #[tokio::test]
    async fn a_zero_ttl_still_stores_and_then_expires() {
        let (_valkey, cache) = cache_with(Duration::ZERO).await;
        cache
            .put(Profile::Coffee, &board(Profile::Coffee))
            .await
            .expect("stores");
        assert_eq!(wait_until_expired(&cache).await, None);
    }

    #[tokio::test]
    async fn the_client_has_a_command_timeout_and_a_bounded_buffer() {
        let (valkey, _cache) = cache_with(SCORE_CACHE_TTL).await;
        let client = connect_client(&valkey.url).await.expect("connects");
        assert_eq!(
            client.perf_config().default_command_timeout,
            COMMAND_TIMEOUT
        );
        assert_eq!(
            client.connection_config().max_command_buffer_len,
            MAX_BUFFERED_COMMANDS
        );
    }

    #[tokio::test]
    async fn ping_answers_while_valkey_runs_and_fails_quickly_once_it_is_gone() {
        let (valkey, _cache) = cache_with(SCORE_CACHE_TTL).await;
        let client = connect_client(&valkey.url).await.expect("connects");
        assert_eq!(ping(&client).await, Ok(()));
        valkey.stop().await.expect("container stops");
        let started = Instant::now();
        assert_eq!(ping(&client).await, Err(StorageError::Unavailable));
        assert!(started.elapsed() < GIVE_UP_WITHIN);
    }
}
