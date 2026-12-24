use chrono::{DateTime, TimeDelta, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{IdempotencyStore, KeptAnswer, RequestTicket, StaleBefore};
use pandu_testkit::FakeIdempotencyStore;
use uuid::Uuid;

fn ticket() -> RequestTicket {
    RequestTicket {
        business_id: Uuid::from_u128(1),
        key: Uuid::from_u128(2),
        request_hash: "abc".to_owned(),
    }
}

fn stale(now: DateTime<Utc>) -> StaleBefore {
    StaleBefore {
        answered: now - TimeDelta::hours(24),
        unanswered: now - TimeDelta::minutes(2),
    }
}

#[tokio::test]
async fn a_claim_is_kept_with_its_answer_until_it_is_stale() {
    let store = FakeIdempotencyStore::default();
    let now = Utc::now();
    let answer = KeptAnswer {
        status: 204,
        content_type: None,
        body: Vec::new(),
    };

    let first = store.claim(&ticket(), now, stale(now)).await.unwrap();
    store.keep_answer(&ticket(), &answer).await.unwrap();
    store.release(&ticket()).await.unwrap();
    let second = store.claim(&ticket(), now, stale(now)).await.unwrap();
    let tomorrow = now + TimeDelta::hours(24);
    let third = store
        .claim(&ticket(), tomorrow, stale(tomorrow))
        .await
        .unwrap();

    assert_eq!(first, None);
    assert_eq!(second.and_then(|kept| kept.answer), Some(answer));
    assert_eq!(third, None);
}

#[tokio::test]
async fn a_failure_is_reported_once_and_claims_nothing() {
    let store = FakeIdempotencyStore::default();
    let now = Utc::now();
    store.fail_next_with(StorageError::Unavailable);

    let refused = store.claim(&ticket(), now, stale(now)).await;

    assert_eq!(refused, Err(StorageError::Unavailable));
    assert_eq!(store.kept(ticket().business_id, ticket().key), None);
}
