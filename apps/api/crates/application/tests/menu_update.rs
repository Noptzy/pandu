use pandu_application::menu::{MenuError, MenuItemView, UpdateMenuItemUseCase};
use pandu_domain::menu::{MenuFieldError, MenuInput, MenuItem};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu, sample_sale};
use uuid::Uuid;

fn seeded() -> (KitchenPorts, MenuItem, MenuItem) {
    let ports = KitchenPorts::default();
    let first = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    let second = sample_menu(kitchen_owner(1).business_id, 2, "Latte");
    ports.store.seed_menu(first.clone());
    ports.store.seed_menu(second.clone());
    ports
        .store
        .seed_sale(sample_sale(&first, 10, "2026-12-17", 8));
    (ports, first, second)
}

async fn updated(
    ports: &KitchenPorts,
    owner: u128,
    id: Uuid,
    changes: MenuInput,
) -> Result<MenuItemView, MenuError> {
    UpdateMenuItemUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(owner), id, changes)
    .await
}

#[tokio::test]
async fn only_the_sent_fields_change_and_sales_figures_stay() {
    let (ports, first, _) = seeded();
    let changes = MenuInput {
        stock: Some(0),
        ..MenuInput::default()
    };

    let view = updated(&ports, 1, first.id, changes).await.unwrap();

    assert_eq!(view.item.fields.stock, 0);
    assert_eq!(view.item.fields.name, "Cappuccino");
    assert!(view.item.updated_at > view.item.created_at);
    assert_eq!(view.sales_count, 1);
    assert!((view.daily_sales - 8.0).abs() < 1e-9);
}

#[tokio::test]
async fn another_business_cannot_see_or_change_the_item() {
    let (ports, first, _) = seeded();

    let result = updated(&ports, 2, first.id, MenuInput::default()).await;

    assert_eq!(result, Err(MenuError::NotFound));
    assert_eq!(ports.store.menu_items()[0], first);
}

#[tokio::test]
async fn the_merged_result_is_checked_not_only_the_new_values() {
    let (ports, first, _) = seeded();
    let changes = MenuInput {
        price: Some(7_999),
        ..MenuInput::default()
    };

    let result = updated(&ports, 1, first.id, changes).await;

    assert_eq!(
        result,
        Err(MenuError::InvalidInput(vec![
            MenuFieldError::CostAbovePrice
        ]))
    );
}

#[tokio::test]
async fn renaming_onto_another_menu_is_refused() {
    let (ports, _, second) = seeded();
    let changes = MenuInput {
        name: Some("cappuccino".to_owned()),
        ..MenuInput::default()
    };

    assert_eq!(
        updated(&ports, 1, second.id, changes).await,
        Err(MenuError::NameTaken)
    );
}
