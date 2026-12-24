#![cfg(feature = "integration")]

#[path = "common/decided.rs"]
mod decided;

use decided::{moment, record, register};
use pandu_domain::StorageError;
use pandu_domain::approval::{Actor, ApprovalStatus};
use pandu_domain::approval::{ApprovalRepository, StatusFilter};
use pandu_infrastructure::db::repository::SeaOrmApprovalRepository;
use pandu_testkit::{TestPostgres, start_postgres};
use uuid::Uuid;

async fn world() -> (TestPostgres, SeaOrmApprovalRepository) {
    let postgres = start_postgres().await.unwrap();
    let approvals = SeaOrmApprovalRepository::new(postgres.connection.clone());
    (postgres, approvals)
}

#[tokio::test]
async fn lists_newest_first_and_only_for_its_own_business() {
    let (postgres, approvals) = world().await;
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let other = register(&postgres.connection, "budi@warung.id").await;
    let older = record(owner.business_id, moment(0));
    let newer = record(owner.business_id, moment(60));
    approvals.insert(&older).await.unwrap();
    approvals.insert(&newer).await.unwrap();

    let mine = approvals
        .list(owner.business_id, StatusFilter::All)
        .await
        .unwrap();
    let theirs = approvals
        .list(other.business_id, StatusFilter::All)
        .await
        .unwrap();

    assert_eq!(mine, [newer, older]);
    assert_eq!(theirs.len(), 0);
}

#[tokio::test]
async fn a_decision_is_saved_with_the_name_and_moves_between_filters() {
    let (postgres, approvals) = world().await;
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let waiting = record(owner.business_id, moment(0));
    approvals.insert(&waiting).await.unwrap();
    let id = waiting.approval.id();
    let actor = Actor {
        user_id: owner.user_id,
        business_id: owner.business_id,
    };

    let (unit, mut locked) = approvals
        .lock(owner.business_id, id)
        .await
        .unwrap()
        .unwrap();
    locked.approval.reject(actor, moment(5)).unwrap();
    let name = approvals.decide(unit, &locked.approval).await.unwrap();

    let decided = approvals
        .list(owner.business_id, StatusFilter::Decided)
        .await
        .unwrap();
    let pending = approvals
        .list(owner.business_id, StatusFilter::Pending)
        .await
        .unwrap();
    assert_eq!(name.as_deref(), Some("Rani Lestari"));
    assert_eq!(decided[0].approval.status(), ApprovalStatus::Rejected);
    assert_eq!(decided[0].decided_by_name.as_deref(), Some("Rani Lestari"));
    assert_eq!(pending.len(), 0);
}

#[tokio::test]
async fn another_business_cannot_lock_it_and_a_dropped_lock_changes_nothing() {
    let (postgres, approvals) = world().await;
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let waiting = record(owner.business_id, moment(0));
    approvals.insert(&waiting).await.unwrap();
    let id = waiting.approval.id();

    let foreign = approvals.lock(Uuid::new_v4(), id).await.unwrap();
    let held = approvals.lock(owner.business_id, id).await.unwrap();
    drop(held);
    let again = approvals.lock(owner.business_id, id).await.unwrap();

    assert!(foreign.is_none());
    assert_eq!(again.unwrap().1, waiting);
}

#[tokio::test]
async fn deciding_something_already_decided_is_refused_by_the_database_guard() {
    let (postgres, approvals) = world().await;
    let owner = register(&postgres.connection, "rani@kopi.id").await;
    let waiting = record(owner.business_id, moment(0));
    approvals.insert(&waiting).await.unwrap();
    let id = waiting.approval.id();
    let actor = Actor {
        user_id: owner.user_id,
        business_id: owner.business_id,
    };
    let (unit, mut locked) = approvals
        .lock(owner.business_id, id)
        .await
        .unwrap()
        .unwrap();
    locked.approval.reject(actor, moment(1)).unwrap();
    approvals.decide(unit, &locked.approval).await.unwrap();

    let (unit, _) = approvals
        .lock(owner.business_id, id)
        .await
        .unwrap()
        .unwrap();
    let second = approvals.decide(unit, &locked.approval).await;

    assert!(matches!(second, Err(StorageError::Corrupt(_))));
}
