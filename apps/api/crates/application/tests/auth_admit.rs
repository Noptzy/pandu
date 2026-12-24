use std::time::Duration;

use pandu_application::auth::AuthError;
use pandu_application::auth::admit::admit;
use pandu_application::auth::limits::LOGIN_PER_IP;
use pandu_domain::StorageError;
use pandu_domain::ports::RateLimit;
use pandu_testkit::FakeRateLimiter;

const TINY: RateLimit = RateLimit {
    bucket: "tiny",
    max_hits: 2,
    window: Duration::from_secs(90),
};

#[tokio::test]
async fn lets_requests_through_until_the_limit_is_passed() {
    let limiter = FakeRateLimiter::default();

    assert!(admit(&limiter, &TINY, "ip").await.is_ok());
    assert!(admit(&limiter, &TINY, "ip").await.is_ok());
    let blocked = admit(&limiter, &TINY, "ip").await;

    assert_eq!(
        blocked,
        Err(AuthError::RateLimited {
            retry_after: Duration::from_secs(90)
        })
    );
}

#[tokio::test]
async fn each_subject_has_its_own_count() {
    let limiter = FakeRateLimiter::default();
    for _ in 0..3 {
        let _ = admit(&limiter, &TINY, "alamat-a").await;
    }

    assert!(admit(&limiter, &TINY, "alamat-b").await.is_ok());
}

#[tokio::test]
async fn a_forced_block_reports_its_own_wait() {
    let limiter = FakeRateLimiter::default();
    limiter.force_block(LOGIN_PER_IP.bucket, Duration::from_secs(7));

    let result = admit(&limiter, &LOGIN_PER_IP, "ip").await;

    assert_eq!(
        result,
        Err(AuthError::RateLimited {
            retry_after: Duration::from_secs(7)
        })
    );
}

#[tokio::test]
async fn a_limiter_that_is_down_is_an_infrastructure_failure() {
    let limiter = FakeRateLimiter::default();
    limiter.fail_with(StorageError::Unavailable);

    let result = admit(&limiter, &TINY, "ip").await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
}
