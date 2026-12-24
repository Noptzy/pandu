use pandu_application::menu::{DeleteMenuItemUseCase, MenuError};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn deleting_a_menu_takes_its_sales_with_it() {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    ports.store.seed_menu(item.clone());
    ports
        .store
        .seed_sale(sample_sale(&item, 10, "2026-12-17", 8));

    DeleteMenuItemUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1), item.id)
        .await
        .unwrap();

    assert_eq!(ports.store.menu_items().len(), 0);
    assert_eq!(ports.store.stored_sales().len(), 0);
}

#[tokio::test]
async fn someone_elses_menu_and_a_second_delete_are_not_found() {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    ports.store.seed_menu(item.clone());
    let delete = DeleteMenuItemUseCase::new(ports.store.clone());

    let stranger = delete.execute(&kitchen_owner(2), item.id).await;
    delete.execute(&kitchen_owner(1), item.id).await.unwrap();
    let again = delete.execute(&kitchen_owner(1), item.id).await;

    assert_eq!(stranger, Err(MenuError::NotFound));
    assert_eq!(again, Err(MenuError::NotFound));
}
