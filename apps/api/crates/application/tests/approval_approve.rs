use pandu_application::approval::ApprovalError;
use pandu_domain::approval::ApprovalStatus;
use pandu_domain::watchlist::SavedBy;
use pandu_testkit::decision_world::{
    approve_approval, decision_ports, owner, reject_approval, seed_pending,
};
use uuid::Uuid;

#[tokio::test]
async fn approving_runs_the_action_and_records_who_and_when() {
    let ports = decision_ports();
    let mine = owner(1);
    let ports = pandu_testkit::decision_world::DecisionPorts {
        approvals: ports.approvals.clone().named(mine.user_id, "Rani Lestari"),
        ..ports
    };
    let id = seed_pending(&ports, &mine, 3);

    let view = approve_approval(&ports).execute(&mine, id).await.unwrap();

    assert_eq!(view.status, ApprovalStatus::Approved);
    assert_eq!(view.decided_by_name.as_deref(), Some("Rani Lestari"));
    assert!(view.decided_at.is_some());
    let items = ports.watchlist.items();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].saved_by, SavedBy::Assistant);
    assert_eq!(items[0].saved_by_user, mine.user_id);
    assert_eq!(items[0].business_id, mine.business_id);
    assert_eq!(items[0].area_id, 3);
    let stored = ports.approvals.get(id).unwrap();
    assert!(stored.approval.state().executed_at().is_some());
}

#[tokio::test]
async fn another_business_is_told_the_request_does_not_exist() {
    let ports = decision_ports();
    let id = seed_pending(&ports, &owner(1), 3);

    let outcome = approve_approval(&ports).execute(&owner(2), id).await;

    assert_eq!(outcome.unwrap_err(), ApprovalError::NotFound);
    assert_eq!(ports.watchlist.items().len(), 0);
    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);
}

#[tokio::test]
async fn an_unknown_id_is_not_found() {
    let ports = decision_ports();

    let outcome = approve_approval(&ports)
        .execute(&owner(1), Uuid::from_u128(5))
        .await;

    assert_eq!(outcome.unwrap_err(), ApprovalError::NotFound);
}

#[tokio::test]
async fn a_decided_request_cannot_be_approved_again() {
    let ports = decision_ports();
    let mine = owner(1);
    let approved = seed_pending(&ports, &mine, 3);
    let rejected = seed_pending(&ports, &mine, 4);
    approve_approval(&ports)
        .execute(&mine, approved)
        .await
        .unwrap();
    reject_approval(&ports)
        .execute(&mine, rejected)
        .await
        .unwrap();

    for (id, status) in [
        (approved, ApprovalStatus::Approved),
        (rejected, ApprovalStatus::Rejected),
    ] {
        let outcome = approve_approval(&ports).execute(&mine, id).await;

        assert_eq!(outcome.unwrap_err(), ApprovalError::AlreadyDecided(status));
    }
    assert_eq!(ports.watchlist.items().len(), 1);
}
