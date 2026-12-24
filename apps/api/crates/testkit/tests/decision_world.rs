use pandu_application::approval::ActionExecutor;
use pandu_domain::approval::{Actor, ApprovalAction};
use pandu_testkit::FakeUnit;
use pandu_testkit::decision_world::{
    add_command, decision_ports, executors, owner, save_watchlist, seed_pending,
};
use uuid::Uuid;

#[test]
fn owners_get_distinct_user_and_business_ids() {
    let first = owner(1);
    let second = owner(2);

    assert_ne!(first.user_id, first.business_id);
    assert_ne!(first.business_id, second.business_id);
}

#[test]
fn a_seeded_request_belongs_to_the_owner_and_waits() {
    let ports = decision_ports();
    let owner = owner(1);

    let id = seed_pending(&ports, &owner, 3);

    let stored = ports.approvals.get(id).unwrap();
    assert_eq!(stored.approval.business_id(), owner.business_id);
    assert_eq!(stored.approval.action(), &save_watchlist(3));
    assert_eq!(add_command(4, "kopi").area_id, Some(4));
}

#[tokio::test]
async fn removing_sales_that_no_longer_exist_runs_and_removes_nothing() {
    let ports = decision_ports();
    let executor = executors(&ports);
    let action = ApprovalAction::DeleteDuplicateSales {
        sale_ids: vec![Uuid::nil()],
    };
    let actor = Actor {
        user_id: Uuid::nil(),
        business_id: Uuid::nil(),
    };

    let described = ActionExecutor::<FakeUnit>::describe(&executor, Uuid::nil(), &action).await;
    let executed = executor
        .execute(&mut FakeUnit::default(), actor, &action)
        .await;

    assert!(described.is_ok());
    assert_eq!(executed, Ok(()));
}
