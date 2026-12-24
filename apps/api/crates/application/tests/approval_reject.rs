use pandu_application::approval::ApprovalError;
use pandu_domain::StorageError;
use pandu_domain::approval::ApprovalStatus;
use pandu_testkit::decision_world::{decision_ports, owner, reject_approval, seed_pending};

#[tokio::test]
async fn rejecting_changes_no_data() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);

    let view = reject_approval(&ports).execute(&mine, id).await.unwrap();

    assert_eq!(view.status, ApprovalStatus::Rejected);
    assert!(view.decided_at.is_some());
    assert_eq!(ports.watchlist.items().len(), 0);
    assert_eq!(ports.areas.list_calls(), 0);
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.state().executed_at(), None);
}

#[tokio::test]
async fn another_business_is_told_the_request_does_not_exist() {
    let ports = decision_ports();
    let id = seed_pending(&ports, &owner(1), 3);

    let outcome = reject_approval(&ports).execute(&owner(2), id).await;

    assert_eq!(outcome.unwrap_err(), ApprovalError::NotFound);
}

#[tokio::test]
async fn a_decided_request_cannot_be_rejected() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);
    reject_approval(&ports).execute(&mine, id).await.unwrap();

    let again = reject_approval(&ports).execute(&mine, id).await;

    assert_eq!(
        again.unwrap_err(),
        ApprovalError::AlreadyDecided(ApprovalStatus::Rejected)
    );
}

#[tokio::test]
async fn a_failed_commit_keeps_the_request_pending() {
    let ports = decision_ports();
    let mine = owner(1);
    let id = seed_pending(&ports, &mine, 3);
    ports
        .approvals
        .fail_next_decide_with(StorageError::Unavailable);

    let failed = reject_approval(&ports).execute(&mine, id).await;

    assert!(failed.is_err());
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);
}
