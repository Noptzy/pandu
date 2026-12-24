use std::time::Duration;

use pandu_domain::ports::RateLimit;
use pandu_infrastructure::auth::digest::sha256_hex;
use pandu_infrastructure::auth::valkey_rate_limiter::rate_key;

const LIMIT: RateLimit = RateLimit {
    bucket: "login-ip",
    max_hits: 5,
    window: Duration::from_mins(1),
};

#[test]
fn rate_keys_hide_the_subject_and_separate_buckets() {
    let key = rate_key(&LIMIT, "203.0.113.7");

    assert_eq!(
        key,
        format!("pandu:rate:v1:login-ip:{}", sha256_hex("203.0.113.7"))
    );
    assert!(!key.contains("203.0.113.7"));
    let other = RateLimit {
        bucket: "register-ip",
        ..LIMIT
    };
    assert_ne!(rate_key(&other, "203.0.113.7"), key);
    assert_ne!(rate_key(&LIMIT, "203.0.113.8"), key);
}

#[cfg(feature = "integration")]
#[path = "common/valkey_keys.rs"]
mod valkey_keys;

#[cfg(feature = "integration")]
mod with_valkey {
    use std::time::Instant;

    use fred::prelude::KeysInterface;
    use pandu_domain::StorageError;
    use pandu_domain::ports::{Admission, RateLimiter};
    use pandu_infrastructure::auth::ValkeyRateLimiter;
    use pandu_infrastructure::cache::valkey_link::connect_client;
    use pandu_testkit::start_valkey;

    use super::*;

    async fn limiter() -> (
        pandu_testkit::TestValkey,
        fred::prelude::Client,
        ValkeyRateLimiter,
    ) {
        let valkey = start_valkey().await.unwrap();
        let client = connect_client(&valkey.url).await.unwrap();
        let limiter = ValkeyRateLimiter::new(client.clone());
        (valkey, client, limiter)
    }

    #[tokio::test]
    async fn allows_the_limit_then_blocks_with_a_wait_inside_the_window() {
        let (_valkey, _client, limiter) = limiter().await;

        for hit in 1..=5 {
            assert_eq!(
                limiter.hit(&LIMIT, "ip").await.unwrap(),
                Admission::Allowed,
                "{hit}"
            );
        }
        let blocked = limiter.hit(&LIMIT, "ip").await.unwrap();

        let Admission::Blocked { retry_after } = blocked else {
            panic!("expected a block");
        };
        assert!(retry_after > Duration::ZERO && retry_after <= LIMIT.window);
    }

    #[tokio::test]
    async fn subjects_and_buckets_are_counted_apart() {
        let (_valkey, _client, limiter) = limiter().await;
        for _ in 0..6 {
            let _ = limiter.hit(&LIMIT, "ip-a").await.unwrap();
        }
        let other_bucket = RateLimit {
            bucket: "register-ip",
            ..LIMIT
        };

        assert_eq!(
            limiter.hit(&LIMIT, "ip-b").await.unwrap(),
            Admission::Allowed
        );
        assert_eq!(
            limiter.hit(&other_bucket, "ip-a").await.unwrap(),
            Admission::Allowed
        );
    }

    #[tokio::test]
    async fn the_window_slides_so_requests_return_after_it_passes() {
        let (_valkey, _client, limiter) = limiter().await;
        let quick = RateLimit {
            window: Duration::from_millis(400),
            max_hits: 2,
            ..LIMIT
        };
        for _ in 0..2 {
            limiter.hit(&quick, "ip").await.unwrap();
        }
        assert!(matches!(
            limiter.hit(&quick, "ip").await.unwrap(),
            Admission::Blocked { .. }
        ));

        tokio::time::sleep(Duration::from_millis(600)).await;

        assert_eq!(limiter.hit(&quick, "ip").await.unwrap(), Admission::Allowed);
    }

    #[tokio::test]
    async fn hammering_while_blocked_does_not_extend_the_block() {
        let (_valkey, _client, limiter) = limiter().await;
        let quick = RateLimit {
            window: Duration::from_millis(500),
            max_hits: 1,
            ..LIMIT
        };
        limiter.hit(&quick, "ip").await.unwrap();

        for _ in 0..20 {
            assert!(matches!(
                limiter.hit(&quick, "ip").await.unwrap(),
                Admission::Blocked { .. }
            ));
        }
        tokio::time::sleep(Duration::from_millis(700)).await;

        assert_eq!(limiter.hit(&quick, "ip").await.unwrap(), Admission::Allowed);
    }

    #[tokio::test]
    async fn fifty_simultaneous_hits_admit_exactly_the_limit() {
        let (_valkey, _client, limiter) = limiter().await;
        let ten = RateLimit {
            max_hits: 10,
            ..LIMIT
        };
        let mut tasks = Vec::new();
        for _ in 0..50 {
            let limiter = limiter.clone();
            tasks.push(tokio::spawn(async move {
                limiter.hit(&ten, "ip").await.unwrap()
            }));
        }

        let mut allowed = 0;
        for task in tasks {
            if task.await.unwrap() == Admission::Allowed {
                allowed += 1;
            }
        }

        assert_eq!(allowed, 10);
    }

    #[tokio::test]
    async fn the_counter_expires_by_itself_and_never_holds_the_subject() {
        let (_valkey, client, limiter) = limiter().await;
        limiter.hit(&LIMIT, "203.0.113.7").await.unwrap();

        let remaining: i64 = client.pttl(rate_key(&LIMIT, "203.0.113.7")).await.unwrap();
        let keys = super::valkey_keys::all_keys(&client).await;

        assert!(remaining > 0 && remaining <= 60_000);
        assert!(keys.iter().all(|key| !key.contains("203.0.113.7")));
    }

    #[tokio::test]
    async fn a_valkey_that_stops_gives_unavailable_quickly() {
        let (valkey, _client, limiter) = limiter().await;
        valkey.stop().await.unwrap();

        let started = Instant::now();
        let result = limiter.hit(&LIMIT, "ip").await;

        assert_eq!(result, Err(StorageError::Unavailable));
        assert!(started.elapsed() < Duration::from_secs(3));
    }
}
