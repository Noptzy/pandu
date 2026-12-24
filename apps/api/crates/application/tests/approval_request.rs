use chrono::NaiveDate;
use pandu_application::approval::{ActionFailure, ApprovalError};
use pandu_domain::StorageError;
use pandu_domain::approval::{ActionError, ActionKind, ApprovalAction, ApprovalStatus};
use pandu_testkit::decision_world::{decision_ports, owner, request_approval, save_watchlist};

#[tokio::test]
async fn a_request_is_stored_pending_and_described_in_plain_indonesian() {
    let ports = decision_ports();
    let owner = owner(1);

    let view = request_approval(&ports)
        .execute(&owner, save_watchlist(3))
        .await
        .unwrap();

    assert_eq!(view.status, ApprovalStatus::Pending);
    assert_eq!(view.kind, ActionKind::SaveWatchlist);
    assert!(view.title.starts_with("Simpan "));
    assert!(view.title.ends_with(" ke daftar incaran"));
    assert!(!view.title.contains('_'));
    assert_eq!(view.decided_at, None);
    assert_eq!(view.decided_by_name, None);
    let stored = ports.approvals.get(view.id).unwrap();
    assert_eq!(stored.approval.business_id(), owner.business_id);
    assert_eq!(stored.summary.details, view.details);
}

#[tokio::test]
async fn asking_changes_no_data_until_it_is_approved() {
    let ports = decision_ports();

    request_approval(&ports)
        .execute(&owner(1), save_watchlist(3))
        .await
        .unwrap();

    assert_eq!(ports.watchlist.items().len(), 0);
}

#[tokio::test]
async fn an_area_that_does_not_exist_is_not_stored() {
    let ports = decision_ports();

    let outcome = request_approval(&ports)
        .execute(&owner(1), save_watchlist(999))
        .await;

    assert_eq!(
        outcome.unwrap_err(),
        ApprovalError::Action(ActionFailure::UnknownArea(999))
    );
    assert_eq!(ports.approvals.all().len(), 0);
}

#[tokio::test]
async fn an_empty_action_is_refused_before_anything_is_read() {
    let ports = decision_ports();
    let action = ApprovalAction::SaveProductionPlan {
        plan_date: NaiveDate::from_ymd_opt(2026, 12, 19).expect("valid date"),
        lines: Vec::new(),
    };

    let outcome = request_approval(&ports).execute(&owner(1), action).await;

    assert_eq!(
        outcome.unwrap_err(),
        ApprovalError::InvalidAction(ActionError::EmptyPlan)
    );
    assert_eq!(ports.areas.list_calls(), 0);
}

#[tokio::test]
async fn a_failing_store_reports_the_failure() {
    let ports = decision_ports();
    ports.approvals.fail_next_with(StorageError::Unavailable);

    let outcome = request_approval(&ports)
        .execute(&owner(1), save_watchlist(3))
        .await;

    assert_eq!(
        outcome.unwrap_err(),
        ApprovalError::Infrastructure(StorageError::Unavailable)
    );
}
