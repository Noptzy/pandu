use pandu_domain::approval::ApprovalStatus;
use pandu_testkit::decision_seed::{
    SEEDED_APPROVAL_ID, SEEDED_AREA_ID, SEEDED_WATCHLIST_ID, seeded_decisions,
};
use pandu_testkit::sample_account;

#[test]
fn the_seed_gives_the_owner_one_pending_request_and_one_saved_area() {
    let account = sample_account("rani@kopi.id", "Kopi Senja");

    let ports = seeded_decisions(&account);

    let approval = ports.approvals.get(SEEDED_APPROVAL_ID).unwrap().approval;
    assert_eq!(approval.status(), ApprovalStatus::Pending);
    assert_eq!(approval.business_id(), account.business.id());
    let items = ports.watchlist.items();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, SEEDED_WATCHLIST_ID);
    assert_eq!(items[0].area_id, SEEDED_AREA_ID);
}
