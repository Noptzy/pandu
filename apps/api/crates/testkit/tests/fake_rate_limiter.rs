use std::time::Duration;

use pandu_domain::StorageError;
use pandu_domain::ports::{Admission, RateLimit, RateLimiter};
use pandu_testkit::FakeRateLimiter;

const LIMIT: RateLimit = RateLimit {
    bucket: "uji",
    max_hits: 3,
    window: Duration::from_mins(2),
};

#[tokio::test]
async fn allows_the_limit_then_blocks_for_the_whole_window() {
    let limiter = FakeRateLimiter::default();

    for _ in 0..3 {
        assert_eq!(limiter.hit(&LIMIT, "a").await.unwrap(), Admission::Allowed);
    }
    assert_eq!(
        limiter.hit(&LIMIT, "a").await.unwrap(),
        Admission::Blocked {
            retry_after: Duration::from_mins(2)
        }
    );
    assert_eq!(limiter.hits("uji", "a"), 4);
}

#[tokio::test]
async fn counts_each_bucket_and_subject_separately() {
    let limiter = FakeRateLimiter::default();
    let other = RateLimit {
        bucket: "lain",
        ..LIMIT
    };

    for _ in 0..4 {
        let _ = limiter.hit(&LIMIT, "a").await;
    }

    assert_eq!(limiter.hit(&LIMIT, "b").await.unwrap(), Admission::Allowed);
    assert_eq!(limiter.hit(&other, "a").await.unwrap(), Admission::Allowed);
    assert_eq!(limiter.hits("tidak-ada", "a"), 0);
}

#[tokio::test]
async fn a_forced_block_applies_to_one_bucket_only() {
    let limiter = FakeRateLimiter::default();
    limiter.force_block("uji", Duration::from_secs(9));

    assert_eq!(
        limiter.hit(&LIMIT, "a").await.unwrap(),
        Admission::Blocked {
            retry_after: Duration::from_secs(9)
        }
    );
    let other = RateLimit {
        bucket: "lain",
        ..LIMIT
    };
    assert_eq!(limiter.hit(&other, "a").await.unwrap(), Admission::Allowed);
}

#[tokio::test]
async fn an_injected_failure_is_returned() {
    let limiter = FakeRateLimiter::default();
    limiter.fail_with(StorageError::Unavailable);

    assert_eq!(
        limiter.hit(&LIMIT, "a").await,
        Err(StorageError::Unavailable)
    );
}
