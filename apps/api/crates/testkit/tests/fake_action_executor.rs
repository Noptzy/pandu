use pandu_application::approval::{ActionExecutor, ActionFailure};
use pandu_domain::StorageError;
use pandu_domain::approval::Actor;
use pandu_testkit::decision_world::save_watchlist;
use pandu_testkit::{FakeActionExecutor, FakeUnit};
use uuid::Uuid;

const ACTOR: Actor = Actor {
    user_id: Uuid::from_u128(1),
    business_id: Uuid::from_u128(2),
};

#[tokio::test]
async fn an_action_counts_as_done_only_after_the_unit_commits() {
    let executor = FakeActionExecutor::default();
    let mut unit = FakeUnit::default();

    executor
        .execute(&mut unit, ACTOR, &save_watchlist(3))
        .await
        .unwrap();

    assert_eq!(executor.attempts(), 1);
    assert_eq!(executor.committed().len(), 0);
    unit.commit();
    assert_eq!(executor.committed(), [save_watchlist(3)]);
}

#[tokio::test]
async fn a_queued_failure_is_returned_once() {
    let executor = FakeActionExecutor::default();
    executor.fail_next_with(ActionFailure::Storage(StorageError::Unavailable));
    let mut unit = FakeUnit::default();

    let first = executor.execute(&mut unit, ACTOR, &save_watchlist(3)).await;
    let second = executor.execute(&mut unit, ACTOR, &save_watchlist(3)).await;

    assert!(first.is_err());
    assert!(second.is_ok());
    assert_eq!(executor.attempts(), 2);
}
