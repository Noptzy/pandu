use pandu_application::sales::{DeleteSaleUseCase, SalesError};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn only_the_owner_can_delete_a_sale_and_only_once() {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    let sale = sample_sale(&item, 10, "2026-12-17", 2);
    ports.store.seed_menu(item);
    ports.store.seed_sale(sale);
    let delete = DeleteSaleUseCase::new(ports.store.clone());

    let stranger = delete.execute(&kitchen_owner(2), sale.id).await;
    let owner = delete.execute(&kitchen_owner(1), sale.id).await;
    let again = delete.execute(&kitchen_owner(1), sale.id).await;

    assert_eq!(stranger, Err(SalesError::NotFound));
    assert_eq!(owner, Ok(()));
    assert_eq!(again, Err(SalesError::NotFound));
}
