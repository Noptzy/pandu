use pandu_application::menu::{DeleteMenuItemUseCase, MenuError, UpdateMenuItemUseCase};
use pandu_application::production::{ProductionError, SetWeightsUseCase, WeightsInput};
use pandu_application::sales::{CreateSaleUseCase, DeleteSaleUseCase, SaleInput, SalesError};
use pandu_domain::StorageError;
use pandu_domain::menu::{MenuInput, MenuItem};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};
use uuid::Uuid;

const DOWN: StorageError = StorageError::Unavailable;

fn seeded() -> (KitchenPorts, MenuItem) {
    let ports = KitchenPorts::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    ports.store.seed_menu(item.clone());
    ports
        .store
        .seed_sale(sample_sale(&item, 10, "2026-12-17", 8));
    (ports, item)
}

async fn restocked(ports: &KitchenPorts, id: Uuid) -> Result<(), MenuError> {
    let changes = MenuInput {
        stock: Some(0),
        ..MenuInput::default()
    };
    UpdateMenuItemUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(1), id, changes)
    .await
    .map(drop)
}

#[tokio::test]
async fn an_update_that_reports_failure_leaves_the_menu_untouched() {
    let (ports, item) = seeded();
    ports.store.fail_sale_reads_with(DOWN);

    let result = restocked(&ports, item.id).await;

    assert_eq!(result, Err(MenuError::Infrastructure(DOWN)));
    assert_eq!(ports.store.menu_items(), [item]);
}

#[tokio::test]
async fn a_menu_store_that_is_down_fails_update_and_delete_without_changes() {
    let (ports, item) = seeded();
    ports.store.fail_with(DOWN);

    let updated = restocked(&ports, item.id).await;
    let deleted = DeleteMenuItemUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1), item.id)
        .await;

    assert_eq!(updated, Err(MenuError::Infrastructure(DOWN)));
    assert_eq!(deleted, Err(MenuError::Infrastructure(DOWN)));
    assert_eq!(ports.store.menu_items(), [item]);
    assert_eq!(ports.store.stored_sales().len(), 1);
}

#[tokio::test]
async fn a_sale_that_cannot_be_written_is_not_half_stored() {
    let (ports, item) = seeded();
    ports.store.fail_inserts_with(DOWN);
    let input = SaleInput {
        date: Some("2026-12-17".to_owned()),
        menu_item_id: Some(item.id.to_string()),
        quantity: Some(1),
        revenue: Some(24_000),
    };

    let result = CreateSaleUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(1), input)
    .await;

    assert_eq!(result.unwrap_err(), SalesError::Infrastructure(DOWN));
    assert_eq!(ports.store.stored_sales().len(), 1);
}

#[tokio::test]
async fn a_sale_delete_with_the_store_down_keeps_the_row() {
    let (ports, _) = seeded();
    let id = ports.store.stored_sales()[0].id;
    ports.store.fail_with(DOWN);

    let result = DeleteSaleUseCase::new(ports.store.clone())
        .execute(&kitchen_owner(1), id)
        .await;

    assert_eq!(result, Err(SalesError::Infrastructure(DOWN)));
    assert_eq!(ports.store.stored_sales().len(), 1);
}

#[tokio::test]
async fn weights_that_cannot_be_saved_report_the_outage() {
    let ports = KitchenPorts::default();
    ports.production.fail_with(DOWN);
    let input = WeightsInput {
        preset: Some("terlaris".to_owned()),
        weights: None,
    };

    let result = SetWeightsUseCase::new(ports.production.clone(), ports.clock.clone())
        .execute(&kitchen_owner(1), input)
        .await;

    assert_eq!(result, Err(ProductionError::Infrastructure(DOWN)));
}
