use chrono::NaiveDate;
use pandu_application::approval::{ActionFailure, ApprovalError};
use pandu_domain::StorageError;
use pandu_domain::approval::{ApprovalAction, ApprovalStatus, ProductionLine};
use pandu_testkit::FakeActionExecutor;
use pandu_testkit::decision_world::{
    approve_approval, approve_with, decision_ports, owner, pending_record, seed_pending,
};
use uuid::Uuid;

#[tokio::test]
async fn two_concurrent_approvals_run_the_action_exactly_once() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);
    let executor = FakeActionExecutor::default();
    let approve = approve_with(&ports, &executor);

    let (first, second) = tokio::join!(approve.execute(&mine, id), approve.execute(&mine, id));

    let outcomes = [first, second];
    assert_eq!(outcomes.iter().filter(|o| o.is_ok()).count(), 1);
    assert!(outcomes.iter().any(|outcome| matches!(
        outcome,
        Err(ApprovalError::AlreadyDecided(ApprovalStatus::Approved))
    )));
    assert_eq!(executor.attempts(), 1);
    assert_eq!(executor.committed().len(), 1);
}

#[tokio::test]
async fn a_failed_action_leaves_the_request_pending_and_it_can_be_approved_again() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);
    let executor = FakeActionExecutor::default();
    executor.fail_next_with(ActionFailure::Storage(StorageError::Unavailable));
    let approve = approve_with(&ports, &executor);

    let failed = approve.execute(&mine, id).await;

    assert_eq!(
        failed.unwrap_err(),
        ApprovalError::Infrastructure(StorageError::Unavailable)
    );
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);
    assert_eq!(executor.committed().len(), 0);

    let retried = approve.execute(&mine, id).await.unwrap();

    assert_eq!(retried.status, ApprovalStatus::Approved);
    assert_eq!(executor.committed().len(), 1);
}

#[tokio::test]
async fn a_failed_commit_discards_the_action_as_well() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);
    ports
        .approvals
        .fail_next_decide_with(StorageError::Unavailable);

    let failed = approve_approval(&ports).execute(&mine, id).await;

    assert_eq!(
        failed.unwrap_err(),
        ApprovalError::Infrastructure(StorageError::Unavailable)
    );
    assert_eq!(ports.watchlist.items().len(), 0);
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);
    assert!(approve_approval(&ports).execute(&mine, id).await.is_ok());
    assert_eq!(ports.watchlist.items().len(), 1);
}

#[tokio::test]
async fn a_failed_write_keeps_the_request_pending() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);
    ports.watchlist.fail_next_with(StorageError::Unavailable);

    let failed = approve_approval(&ports).execute(&mine, id).await;

    assert!(failed.is_err());
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);
}

#[tokio::test]
async fn a_plan_whose_menus_are_gone_stays_pending() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = Uuid::from_u128(100);
    let action = ApprovalAction::SaveProductionPlan {
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
        lines: vec![ProductionLine {
            menu_item_id: Uuid::from_u128(9),
            quantity: 5,
        }],
    };
    ports
        .approvals
        .seed(pending_record(&ports, id, mine.business_id, action));

    let outcome = approve_approval(&ports).execute(&mine, id).await;

    assert_eq!(
        outcome.unwrap_err(),
        ApprovalError::Action(ActionFailure::MenuGone)
    );
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);
}
