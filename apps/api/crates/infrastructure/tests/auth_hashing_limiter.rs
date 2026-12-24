use std::time::{Duration, Instant};

use pandu_domain::ports::HashError;
use pandu_infrastructure::auth::hashing_limiter::{HashingLimiter, SLOT_WAIT, default_slots};

#[test]
fn the_default_is_cores_minus_one_and_never_below_one() {
    let cores = std::thread::available_parallelism().unwrap().get();

    assert_eq!(default_slots(), cores.saturating_sub(1).max(1));
    assert!(default_slots() >= 1);
}

#[test]
fn slots_wait_two_seconds_before_giving_up() {
    assert_eq!(SLOT_WAIT, Duration::from_secs(2));
}

#[tokio::test]
async fn runs_work_and_returns_its_result() {
    let limiter = HashingLimiter::new(2, Duration::from_millis(200));

    assert_eq!(limiter.run(|| 21 * 2).await, Ok(42));
}

#[tokio::test]
async fn zero_slots_is_treated_as_one_so_hashing_never_deadlocks() {
    let limiter = HashingLimiter::new(0, Duration::from_millis(200));

    assert_eq!(limiter.run(|| "ok").await, Ok("ok"));
}

#[tokio::test]
async fn when_every_slot_is_busy_the_caller_gets_saturated_after_the_wait() {
    let limiter = HashingLimiter::new(1, Duration::from_millis(100));
    let busy = limiter.clone();
    let holder = tokio::spawn(async move {
        busy.run(|| std::thread::sleep(Duration::from_millis(600)))
            .await
    });
    tokio::time::sleep(Duration::from_millis(100)).await;

    let started = Instant::now();
    let result = limiter.run(|| ()).await;

    assert_eq!(result, Err(HashError::Saturated));
    assert!(started.elapsed() < Duration::from_millis(500));
    assert_eq!(holder.await.unwrap(), Ok(()));
}

#[tokio::test]
async fn a_slot_is_free_again_as_soon_as_the_work_finishes() {
    let limiter = HashingLimiter::new(1, Duration::from_millis(100));

    for round in 0..5 {
        assert_eq!(limiter.run(move || round).await, Ok(round));
    }
}

#[tokio::test]
async fn a_panicking_job_is_a_failure_and_still_frees_its_slot() {
    let limiter = HashingLimiter::new(1, Duration::from_millis(200));

    let failed = limiter.run(|| -> u8 { panic!("boom") }).await;

    assert_eq!(failed, Err(HashError::Failed));
    assert_eq!(limiter.run(|| 7).await, Ok(7));
}
