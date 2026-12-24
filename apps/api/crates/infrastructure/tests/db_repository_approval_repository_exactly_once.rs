#![cfg(feature = "integration")]

#[path = "common/decided.rs"]
mod decided;
#[path = "common/seeded.rs"]
mod seeded;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use decided::{moment, record, register};
use pandu_application::approval::{
    ActionExecutor, ActionFailure, ApprovalError, ApproveApprovalUseCase, SaveWatchlistExecutor,
};
use pandu_domain::StorageError;
use pandu_domain::approval::{ActionSummary, ApprovalRepository, StatusFilter};
use pandu_domain::approval::{Actor, ApprovalAction, ApprovalStatus};
use pandu_domain::watchlist::WatchlistRepository;
use pandu_infrastructure::auth::SystemClock;
use pandu_infrastructure::db::repository::{
    SeaOrmApprovalRepository, SeaOrmAreaRepository, SeaOrmWatchlistRepository,
};
use pandu_testkit::FakeScoreCache;
use sea_orm::{DatabaseConnection, DatabaseTransaction};
use seeded::seeded_postgres;
use uuid::Uuid;

type Save = SaveWatchlistExecutor<
    SeaOrmWatchlistRepository,
    SeaOrmAreaRepository,
    FakeScoreCache,
    SystemClock,
>;

#[derive(Clone)]
struct Slow {
    inner: Arc<Save>,
    attempts: Arc<AtomicUsize>,
    fail_after_write: Arc<AtomicBool>,
}

impl ActionExecutor<DatabaseTransaction> for Slow {
    async fn describe(
        &self,
        business_id: Uuid,
        action: &ApprovalAction,
    ) -> Result<ActionSummary, ActionFailure> {
        self.inner.describe(business_id, action).await
    }

    async fn execute(
        &self,
        unit: &mut DatabaseTransaction,
        actor: Actor,
        action: &ApprovalAction,
    ) -> Result<(), ActionFailure> {
        self.attempts.fetch_add(1, Ordering::SeqCst);
        self.inner.execute(unit, actor, action).await?;
        tokio::time::sleep(Duration::from_millis(300)).await;
        if self.fail_after_write.swap(false, Ordering::SeqCst) {
            return Err(ActionFailure::Storage(StorageError::Unavailable));
        }
        Ok(())
    }
}

fn slow(db: &DatabaseConnection) -> Slow {
    let save = SaveWatchlistExecutor::new(
        SeaOrmWatchlistRepository::new(db.clone()),
        SeaOrmAreaRepository::new(db.clone()),
        FakeScoreCache::default(),
        SystemClock,
    );
    Slow {
        inner: Arc::new(save),
        attempts: Arc::default(),
        fail_after_write: Arc::default(),
    }
}

#[tokio::test]
async fn two_concurrent_approvals_on_postgres_run_the_action_exactly_once() {
    let postgres = seeded_postgres().await;
    let db = &postgres.connection;
    let owner = register(db, "rani@kopi.id").await;
    let approvals = SeaOrmApprovalRepository::new(db.clone());
    let waiting = record(owner.business_id, moment(0));
    approvals.insert(&waiting).await.unwrap();
    let executor = slow(db);
    let approve = ApproveApprovalUseCase::new(approvals.clone(), executor.clone(), SystemClock);
    let id = waiting.approval.id();

    let (first, second) = tokio::join!(approve.execute(&owner, id), approve.execute(&owner, id));

    let outcomes = [first, second];
    assert_eq!(outcomes.iter().filter(|outcome| outcome.is_ok()).count(), 1);
    assert!(outcomes.contains(&Err(ApprovalError::AlreadyDecided(
        ApprovalStatus::Approved
    ))));
    assert_eq!(executor.attempts.load(Ordering::SeqCst), 1);
    let saved = SeaOrmWatchlistRepository::new(db.clone())
        .list(owner.business_id)
        .await
        .unwrap();
    assert_eq!(saved.len(), 1);
}

#[tokio::test]
async fn a_failure_after_the_write_rolls_back_and_it_can_be_approved_again() {
    let postgres = seeded_postgres().await;
    let db = &postgres.connection;
    let owner = register(db, "rani@kopi.id").await;
    let approvals = SeaOrmApprovalRepository::new(db.clone());
    let watchlist = SeaOrmWatchlistRepository::new(db.clone());
    let waiting = record(owner.business_id, moment(0));
    approvals.insert(&waiting).await.unwrap();
    let executor = slow(db);
    executor.fail_after_write.store(true, Ordering::SeqCst);
    let approve = ApproveApprovalUseCase::new(approvals.clone(), executor, SystemClock);
    let id = waiting.approval.id();

    let failed = approve.execute(&owner, id).await;
    let after_failure = watchlist.list(owner.business_id).await.unwrap();
    let pending = approvals
        .list(owner.business_id, StatusFilter::Pending)
        .await
        .unwrap();
    let retried = approve.execute(&owner, id).await.unwrap();

    assert_eq!(
        failed,
        Err(ApprovalError::Infrastructure(StorageError::Unavailable))
    );
    assert_eq!(after_failure.len(), 0);
    assert_eq!(pending.len(), 1);
    assert_eq!(retried.status, ApprovalStatus::Approved);
    assert_eq!(watchlist.list(owner.business_id).await.unwrap().len(), 1);
}
