use pandu_application::menu::{ListMenuUseCase, MenuListInput};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu};

#[tokio::test]
async fn a_menu_that_never_sold_has_zero_figures_not_missing_ones() {
    let ports = KitchenPorts::default();
    ports
        .store
        .seed_menu(sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino"));

    let page = ListMenuUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(1), MenuListInput::default())
    .await
    .unwrap();

    assert_eq!(page.items[0].sales_count, 0);
    assert_eq!(page.items[0].daily_sales.to_bits(), 0);
}
