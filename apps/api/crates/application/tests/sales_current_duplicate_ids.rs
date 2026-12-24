use pandu_application::sales::CurrentDuplicateSaleIdsUseCase;
use pandu_domain::sales::SaleRepository;
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn deleting_the_current_ids_leaves_one_copy_of_each_sale() {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    ports.store.seed_menu(item.clone());
    for id in [20, 21, 22] {
        ports
            .store
            .seed_sale(sample_sale(&item, id, "2026-12-17", 2));
    }
    let ids = CurrentDuplicateSaleIdsUseCase::new(ports.store.clone());
    let business = kitchen_owner(1).business_id;

    let found = ids.execute(business).await.unwrap();
    ports.store.delete(business, &found).await.unwrap();

    assert_eq!(found.len(), 2);
    let left: Vec<u128> = ports
        .store
        .stored_sales()
        .iter()
        .map(|sale| sale.id.as_u128())
        .collect();
    assert_eq!(left, [20]);
    assert_eq!(ids.execute(business).await.unwrap().len(), 0);
}
