use chrono::TimeDelta;
use pandu_application::auth::Delivery;
use pandu_application::auth::use_cases::{
    DELIVERY_ATTEMPTS, DELIVERY_LEASE, FIRST_RETRY_DELAY, retry_delay,
};
use pandu_domain::StorageError;
use pandu_domain::ports::{Clock, EmailError};
use pandu_testkit::FakeRecoveryPorts;
use pandu_testkit::auth_world::EMAIL;
use pandu_testkit::recovery_world::{forgot, forgot_command, world};
use uuid::Uuid;

async fn queued() -> FakeRecoveryPorts {
    let (_, ports) = world();
    forgot(&ports).execute(forgot_command(EMAIL)).await.unwrap();
    ports
}

#[tokio::test]
async fn a_failed_email_waits_and_is_then_sent_exactly_once() {
    let ports = queued().await;
    let delivery = ports.delivery();
    ports.mailer.fail_next_with(EmailError::Unreachable);

    let first = delivery.execute().await;
    let too_early = delivery.execute().await;
    ports.clock.advance(FIRST_RETRY_DELAY * 2);
    let second = delivery.execute().await;
    let after = delivery.execute().await;

    assert_eq!(first, Ok(Delivery::Postponed));
    assert_eq!(too_early, Ok(Delivery::Idle));
    assert_eq!(second, Ok(Delivery::Finished));
    assert_eq!(after, Ok(Delivery::Idle));
    assert_eq!(ports.mailer.sent().len(), 1);
    let user_id = ports.users.accounts()[0].user.id();
    assert_eq!(ports.resets.pending_for(user_id), 1);
}

#[tokio::test]
async fn an_email_that_never_goes_through_is_dropped_after_the_last_attempt() {
    let ports = queued().await;
    let delivery = ports.delivery();
    ports.mailer.fail_always_with(EmailError::Rejected);

    for attempt in 1..DELIVERY_ATTEMPTS {
        assert_eq!(
            delivery.execute().await,
            Ok(Delivery::Postponed),
            "{attempt}"
        );
        ports.clock.advance(TimeDelta::hours(1));
    }
    let last = delivery.execute().await;

    assert_eq!(last, Ok(Delivery::Dropped));
    assert_eq!(ports.outbox.requests(), []);
    assert_eq!(ports.mailer.attempts(), 6);
}

#[tokio::test]
async fn a_storage_failure_while_issuing_sends_nothing_and_keeps_the_request() {
    let ports = queued().await;
    ports.resets.fail_next_with(StorageError::Unavailable);

    let outcome = ports.delivery().execute().await;

    assert_eq!(outcome, Ok(Delivery::Postponed));
    assert_eq!(ports.mailer.attempts(), 0);
    assert_eq!(ports.outbox.requests().len(), 1);
}

#[tokio::test]
async fn a_failing_user_lookup_sends_nothing_and_stores_no_token() {
    let ports = queued().await;
    let user_id = ports.users.accounts()[0].user.id();
    ports.users.fail_next_read_with(StorageError::Unavailable);

    let outcome = ports.delivery().execute().await;

    assert_eq!(outcome, Ok(Delivery::Postponed));
    assert_eq!(ports.resets.rows_for(user_id), 0);
    assert_eq!(ports.mailer.attempts(), 0);
}

#[tokio::test]
async fn an_unreadable_outbox_is_an_error_and_nothing_is_sent() {
    let ports = queued().await;
    ports.outbox.fail_next_with(StorageError::Unavailable);

    let outcome = ports.delivery().execute().await;

    assert_eq!(outcome, Err(StorageError::Unavailable));
    assert_eq!(ports.mailer.attempts(), 0);
}

#[tokio::test]
async fn a_worker_that_dies_mid_delivery_leaves_the_request_to_the_next_one() {
    let ports = queued().await;
    let now = ports.clock.now();
    pandu_domain::ports::EmailOutbox::claim(&ports.outbox, now, now + DELIVERY_LEASE)
        .await
        .unwrap();

    let while_leased = ports.delivery().execute().await;
    ports.clock.advance(DELIVERY_LEASE);
    let after_the_lease = ports.delivery().execute().await;

    assert_eq!(while_leased, Ok(Delivery::Idle));
    assert_eq!(after_the_lease, Ok(Delivery::Finished));
}

#[test]
fn the_wait_doubles_with_every_attempt_and_carries_at_most_a_quarter_of_jitter() {
    for (attempts, seconds) in [(1, 30), (2, 60), (3, 120), (4, 240), (5, 480)] {
        let base = TimeDelta::seconds(seconds);

        assert_eq!(retry_delay(attempts, Uuid::nil()), base);
        assert_eq!(retry_delay(attempts, Uuid::max()), base + base / 4);
    }
}

#[test]
fn absurd_attempt_counts_neither_panic_nor_wait_forever() {
    assert_eq!(retry_delay(0, Uuid::nil()), FIRST_RETRY_DELAY);
    assert_eq!(retry_delay(u32::MAX, Uuid::nil()), FIRST_RETRY_DELAY * 32);
}
