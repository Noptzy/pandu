use pandu_application::approval::ApprovalView;
use pandu_domain::approval::{Actor, ApprovalStatus};
use pandu_testkit::decision_world::{decision_ports, pending_record, save_watchlist};
use uuid::Uuid;

#[test]
fn a_pending_record_has_no_decision() {
    let ports = decision_ports();
    let record = pending_record(
        &ports,
        Uuid::from_u128(1),
        Uuid::from_u128(2),
        save_watchlist(3),
    );

    let view = ApprovalView::new(&record);

    assert_eq!(view.status, ApprovalStatus::Pending);
    assert_eq!(view.decided_at, None);
    assert_eq!(view.title, record.summary.title);
}

#[test]
fn a_decided_record_shows_when_and_by_whom() {
    let ports = decision_ports();
    let mut record = pending_record(
        &ports,
        Uuid::from_u128(1),
        Uuid::from_u128(2),
        save_watchlist(3),
    );
    let at = record.approval.requested_at();
    let actor = Actor {
        user_id: Uuid::from_u128(9),
        business_id: Uuid::from_u128(2),
    };
    record.approval.reject(actor, at).unwrap();
    record.decided_by_name = Some("Rani".to_owned());

    let view = ApprovalView::new(&record);

    assert_eq!(view.status, ApprovalStatus::Rejected);
    assert_eq!(view.decided_at, Some(at));
    assert_eq!(view.decided_by_name.as_deref(), Some("Rani"));
}
