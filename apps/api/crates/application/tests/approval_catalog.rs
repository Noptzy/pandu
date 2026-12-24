use pandu_application::approval::{ApprovalCatalog, ApprovalError, ApprovalUseCases};
use pandu_domain::approval::{ApprovalAction, ApprovalStatus};
use pandu_testkit::decision_world::{
    FakeExecutors, decision_ports, executors, owner, save_watchlist,
};
use pandu_testkit::{FakeApprovalStore, FakeClock};

type Catalog = ApprovalUseCases<FakeApprovalStore, FakeExecutors, FakeClock>;

fn catalog() -> Catalog {
    let ports = decision_ports();
    ApprovalUseCases::new(
        ports.approvals.clone(),
        executors(&ports),
        ports.clock.clone(),
    )
}

#[tokio::test]
async fn requests_lists_and_decides_through_the_trait() {
    let built = catalog();
    let catalog: &dyn ApprovalCatalog = &built;
    let owner = owner(1);

    let requested = catalog.request(&owner, save_watchlist(3)).await.unwrap();
    let pending = catalog.list(&owner, Some("pending")).await.unwrap();
    let approved = catalog.approve(&owner, requested.id).await.unwrap();
    let again = catalog.reject(&owner, requested.id).await;

    assert_eq!(pending, std::slice::from_ref(&requested));
    assert_eq!(approved.status, ApprovalStatus::Approved);
    assert_eq!(
        again,
        Err(ApprovalError::AlreadyDecided(ApprovalStatus::Approved))
    );
}

#[tokio::test]
async fn an_action_without_anything_to_do_is_refused_and_stores_nothing() {
    let catalog = catalog();
    let owner = owner(1);

    let refused = catalog
        .request(
            &owner,
            ApprovalAction::DeleteDuplicateSales { sale_ids: vec![] },
        )
        .await;

    assert!(matches!(refused, Err(ApprovalError::InvalidAction(_))));
    assert_eq!(catalog.list(&owner, None).await.unwrap().len(), 0);
}
