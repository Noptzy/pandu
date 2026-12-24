use std::cell::Cell;
use std::time::Duration;

use pandu_application::auth::Delivery;
use pandu_domain::StorageError;
use pandu_worker::delivery_loop::{IDLE_PAUSE, TROUBLE_PAUSE, deliver_until};
use tokio::time::{Instant, sleep, timeout};

async fn calls_within(window: Duration, answer: Result<Delivery, StorageError>) -> u32 {
    let calls = Cell::new(0);
    deliver_until(sleep(window), async || {
        calls.set(calls.get() + 1);
        tokio::task::yield_now().await;
        answer.clone()
    })
    .await;
    calls.get()
}

#[tokio::test(start_paused = true)]
async fn an_idle_outbox_is_asked_once_per_pause() {
    let calls = calls_within(IDLE_PAUSE * 10 + IDLE_PAUSE / 2, Ok(Delivery::Idle)).await;

    assert_eq!(calls, 11);
}

#[tokio::test(start_paused = true)]
async fn trouble_slows_the_loop_down_but_never_ends_it() {
    let calls = calls_within(
        TROUBLE_PAUSE * 3 + TROUBLE_PAUSE / 2,
        Err(StorageError::Unavailable),
    )
    .await;

    assert_eq!(calls, 4);
}

#[tokio::test(start_paused = true)]
async fn waiting_requests_are_delivered_back_to_back() {
    let left = Cell::new(50);
    let started = Instant::now();
    let finished_at = Cell::new(started);

    deliver_until(sleep(IDLE_PAUSE / 2), async || {
        if left.get() == 0 {
            return Ok(Delivery::Idle);
        }
        left.set(left.get() - 1);
        finished_at.set(Instant::now());
        Ok(Delivery::Finished)
    })
    .await;

    assert_eq!(left.get(), 0);
    assert!(finished_at.get() - started < IDLE_PAUSE);
}

#[tokio::test(start_paused = true)]
async fn a_delivery_in_progress_is_finished_before_stopping() {
    let finished = Cell::new(false);

    deliver_until(std::future::ready(()), async || {
        sleep(Duration::from_secs(9)).await;
        finished.set(true);
        Ok(Delivery::Finished)
    })
    .await;

    assert!(finished.get());
}

#[tokio::test(start_paused = true)]
async fn without_a_stop_signal_the_loop_runs_on() {
    let endless = deliver_until(std::future::pending(), async || Ok(Delivery::Idle));

    assert!(timeout(Duration::from_secs(600), endless).await.is_err());
}
