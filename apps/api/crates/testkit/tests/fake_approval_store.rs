use pandu_domain::StorageError;
use pandu_domain::approval::{Actor, ApprovalStatus};
use pandu_domain::approval::{ApprovalRepository, StatusFilter};
use pandu_testkit::decision_world::{decision_ports, pending_record, save_watchlist};
use uuid::Uuid;

const BUSINESS: Uuid = Uuid::from_u128(10);
const ID: Uuid = Uuid::from_u128(20);

#[tokio::test]
async fn a_record_is_only_visible_to_its_business() {
    let ports = decision_ports();
    let record = pending_record(&ports, ID, BUSINESS, save_watchlist(3));
    ports.approvals.insert(&record).await.unwrap();

    let mine = ports
        .approvals
        .list(BUSINESS, StatusFilter::All)
        .await
        .unwrap();
    let theirs = ports
        .approvals
        .list(Uuid::nil(), StatusFilter::All)
        .await
        .unwrap();
    let locked = ports.approvals.lock(Uuid::nil(), ID).await.unwrap();

    assert_eq!(mine, [record]);
    assert_eq!(theirs.len(), 0);
    assert!(locked.is_none());
}

#[tokio::test]
async fn deciding_stores_the_new_state_and_the_name() {
    let ports = decision_ports();
    let store = ports.approvals.clone().named(Uuid::from_u128(1), "Rani");
    store.seed(pending_record(&ports, ID, BUSINESS, save_watchlist(3)));
    let actor = Actor {
        user_id: Uuid::from_u128(1),
        business_id: BUSINESS,
    };

    let (unit, mut record) = store.lock(BUSINESS, ID).await.unwrap().unwrap();
    record
        .approval
        .reject(actor, record.approval.requested_at())
        .unwrap();
    let name = store.decide(unit, &record.approval).await.unwrap();

    assert_eq!(name.as_deref(), Some("Rani"));
    let stored = store.get(ID).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Rejected);
    assert_eq!(store.all().len(), 1);
}

#[tokio::test]
async fn failures_are_reported_once() {
    let ports = decision_ports();
    ports.approvals.fail_next_with(StorageError::Unavailable);

    let first = ports.approvals.list(BUSINESS, StatusFilter::All).await;
    let second = ports.approvals.list(BUSINESS, StatusFilter::All).await;

    assert_eq!(first, Err(StorageError::Unavailable));
    assert_eq!(second, Ok(Vec::new()));
}

#[tokio::test]
async fn a_failed_decision_leaves_the_record_pending() {
    let ports = decision_ports();
    ports
        .approvals
        .seed(pending_record(&ports, ID, BUSINESS, save_watchlist(3)));
    ports
        .approvals
        .fail_next_decide_with(StorageError::Unavailable);

    let (unit, record) = ports.approvals.lock(BUSINESS, ID).await.unwrap().unwrap();
    let result = ports.approvals.decide(unit, &record.approval).await;

    assert_eq!(result, Err(StorageError::Unavailable));
    let stored = ports.approvals.get(ID).unwrap();
    assert_eq!(stored.approval.status(), ApprovalStatus::Pending);
}
