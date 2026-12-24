use pandu_domain::approval::ApprovalAction;
use pandu_domain::sales::SaleRepository;
use pandu_testkit::decision_world::{
    DecisionPorts, approve_approval, decision_ports, owner, request_approval,
};
use pandu_testkit::kitchen_world::{sample_menu, sample_sale};
use uuid::Uuid;

fn three_identical_sales() -> (DecisionPorts, Vec<Uuid>) {
    let ports = decision_ports();
    let item = sample_menu(owner(1).business_id, 1, "Cappuccino");
    ports.kitchen.store.seed_menu(item.clone());
    let ids = [10, 11, 12]
        .map(|id| {
            let sale = sample_sale(&item, id, "2026-12-17", 2);
            ports.kitchen.store.seed_sale(sale);
            sale.id
        })
        .to_vec();
    (ports, ids)
}

async fn approve_removal(ports: &DecisionPorts, sale_ids: Vec<Uuid>, gone: &[Uuid]) -> Vec<Uuid> {
    let action = ApprovalAction::DeleteDuplicateSales { sale_ids };
    let asked = request_approval(ports)
        .execute(&owner(1), action)
        .await
        .unwrap();
    let business = owner(1).business_id;
    ports.kitchen.store.delete(business, gone).await.unwrap();
    approve_approval(ports)
        .execute(&owner(1), asked.id)
        .await
        .unwrap();
    let mut left: Vec<Uuid> = ports
        .kitchen
        .store
        .stored_sales()
        .iter()
        .map(|sale| sale.id)
        .collect();
    left.sort_unstable();
    left
}

#[tokio::test]
async fn only_the_requested_copies_are_removed() {
    let (ports, ids) = three_identical_sales();

    let left = approve_removal(&ports, vec![ids[2]], &[]).await;

    assert_eq!(left, ids[..2]);
}

#[tokio::test]
async fn the_oldest_row_is_kept_even_when_it_was_requested() {
    let (ports, ids) = three_identical_sales();

    let left = approve_removal(&ports, ids.clone(), &[]).await;

    assert_eq!(left, ids[..1]);
}

#[tokio::test]
async fn a_copy_that_became_the_only_row_stays() {
    let (ports, ids) = three_identical_sales();

    let left = approve_removal(&ports, vec![ids[1], ids[2]], &ids[..2]).await;

    assert_eq!(left, ids[2..]);
}
