use chrono::TimeDelta;
use pandu_application::approval::ApprovalError;
use pandu_domain::StorageError;
use pandu_testkit::decision_world::{
    decision_ports, list_approvals, owner, reject_approval, seed_pending,
};

#[tokio::test]
async fn the_newest_request_comes_first_and_only_the_owners_own() {
    let ports = decision_ports();
    let mine = owner(1);
    let older = seed_pending(&ports, &mine, 1);
    ports.clock.advance(TimeDelta::minutes(5));
    let newer = seed_pending(&ports, &mine, 2);
    let theirs = seed_pending(&ports, &owner(2), 3);

    let listed = list_approvals(&ports).execute(&mine, None).await.unwrap();

    let ids: Vec<_> = listed.iter().map(|view| view.id).collect();
    assert_eq!(ids, [newer, older]);
    assert!(!ids.contains(&theirs));
}

#[tokio::test]
async fn pending_and_decided_are_separated() {
    let ports = decision_ports();
    let mine = owner(1);
    let decided = seed_pending(&ports, &mine, 1);
    let waiting = seed_pending(&ports, &mine, 2);
    reject_approval(&ports)
        .execute(&mine, decided)
        .await
        .unwrap();

    let pending = list_approvals(&ports)
        .execute(&mine, Some("pending"))
        .await
        .unwrap();
    let history = list_approvals(&ports)
        .execute(&mine, Some("decided"))
        .await
        .unwrap();

    assert_eq!(pending.iter().map(|v| v.id).collect::<Vec<_>>(), [waiting]);
    assert_eq!(history.iter().map(|v| v.id).collect::<Vec<_>>(), [decided]);
}

#[tokio::test]
async fn an_unknown_status_is_refused() {
    let ports = decision_ports();

    for status in ["", "approved", "PENDING"] {
        let outcome = list_approvals(&ports)
            .execute(&owner(1), Some(status))
            .await;

        assert_eq!(
            outcome.unwrap_err(),
            ApprovalError::UnknownStatusFilter(status.to_owned())
        );
    }
}

#[tokio::test]
async fn a_failing_store_reports_the_failure() {
    let ports = decision_ports();
    ports.approvals.fail_next_with(StorageError::Unavailable);

    let outcome = list_approvals(&ports).execute(&owner(1), None).await;

    assert_eq!(
        outcome.unwrap_err(),
        ApprovalError::Infrastructure(StorageError::Unavailable)
    );
}
