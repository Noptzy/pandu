use std::sync::Arc;

use pandu_application::approval::{ActionExecutor, ActionFailure};
use pandu_domain::StorageError;
use pandu_domain::approval::{ActionKind, Actor, ApprovalAction};
use pandu_testkit::decision_world::save_watchlist;
use pandu_testkit::{FakeActionExecutor, FakeUnit};
use uuid::Uuid;

const ACTOR: Actor = Actor {
    user_id: Uuid::from_u128(1),
    business_id: Uuid::from_u128(2),
};

#[tokio::test]
async fn a_shared_executor_runs_the_same_action_as_the_one_inside() {
    let inner = FakeActionExecutor::default();
    let shared = Arc::new(inner.clone());
    let mut unit = FakeUnit::default();
    let action: ApprovalAction = save_watchlist(3);

    let summary = shared.describe(Uuid::nil(), &action).await.unwrap();
    shared.execute(&mut unit, ACTOR, &action).await.unwrap();
    unit.commit();

    assert_eq!(summary.title, "Judul save_watchlist");
    assert_eq!(inner.committed(), [action]);
}

#[test]
fn failures_name_the_action_in_their_message() {
    let unavailable = ActionFailure::Unavailable(ActionKind::DeleteDuplicateSales);
    let storage = ActionFailure::from(StorageError::Unavailable);

    assert_eq!(
        unavailable.to_string(),
        "tindakan delete_duplicate_sales belum bisa dijalankan"
    );
    assert_eq!(storage.to_string(), "penyimpanan tidak bisa dijangkau");
}
