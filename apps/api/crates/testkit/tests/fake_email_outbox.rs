use chrono::{DateTime, TimeDelta, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{EmailOutbox, EmailRequest};
use pandu_testkit::FakeEmailOutbox;
use uuid::Uuid;

fn request(number: u128) -> EmailRequest {
    EmailRequest::PasswordChanged {
        user_id: Uuid::from_u128(number),
    }
}

fn start() -> DateTime<Utc> {
    DateTime::from_timestamp(1_798_000_000, 0).unwrap()
}

const LEASE: TimeDelta = TimeDelta::minutes(2);

#[tokio::test]
async fn a_claimed_request_is_hidden_until_its_lease_ends_and_counts_attempts() {
    let outbox = FakeEmailOutbox::default();
    let id = Uuid::from_u128(9);
    outbox.enqueue(id, &request(1), start()).await.unwrap();

    let first = outbox.claim(start(), start() + LEASE).await.unwrap();
    let hidden = outbox.claim(start(), start() + LEASE).await.unwrap();
    let again = outbox.claim(start() + LEASE, start() + LEASE * 2).await;

    assert_eq!(
        first.map(|queued| (queued.id, queued.attempts)),
        Some((id, 1))
    );
    assert_eq!(hidden, None);
    assert_eq!(again.unwrap().map(|queued| queued.attempts), Some(2));
}

#[tokio::test]
async fn postponing_and_removing_touch_only_the_named_request() {
    let outbox = FakeEmailOutbox::default();
    outbox.push(Uuid::from_u128(1), request(1), start());
    outbox.push(Uuid::from_u128(2), request(2), start());

    outbox
        .postpone(Uuid::from_u128(1), start() + LEASE)
        .await
        .unwrap();
    outbox.remove(Uuid::from_u128(2)).await.unwrap();

    assert_eq!(outbox.requests(), [request(1)]);
    assert_eq!(outbox.next_available_at(), Some(start() + LEASE));
}

#[tokio::test]
async fn a_failure_is_reported_once_and_changes_nothing() {
    let outbox = FakeEmailOutbox::default();
    outbox.fail_next_with(StorageError::Unavailable);

    let refused = outbox.enqueue(Uuid::nil(), &request(1), start()).await;

    assert_eq!(refused, Err(StorageError::Unavailable));
    assert_eq!(outbox.requests(), []);
    assert_eq!(outbox.claim(start(), start() + LEASE).await, Ok(None));
}
