use pandu_application::menu::{CreateMenuItemUseCase, MAX_MENU_ITEMS, MenuError, MenuItemView};
use pandu_domain::StorageError;
use pandu_domain::menu::{MenuFieldError, MenuInput};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner, sample_menu};

fn input(name: &str) -> MenuInput {
    MenuInput {
        name: Some(name.to_owned()),
        price: Some(24_000),
        cost: Some(8_000),
        stock: Some(0),
        shelf_life_days: Some(1),
        ..MenuInput::default()
    }
}

async fn created(ports: &KitchenPorts, name: &str) -> Result<MenuItemView, MenuError> {
    CreateMenuItemUseCase::new(ports.store.clone(), ports.clock.clone())
        .execute(&kitchen_owner(1), input(name))
        .await
}

#[tokio::test]
async fn a_new_menu_is_stored_for_the_owners_business_only() {
    let ports = KitchenPorts::default();

    let view = created(&ports, "Cappuccino").await.unwrap();

    assert_eq!(view.item.business_id, kitchen_owner(1).business_id);
    assert_eq!((view.sales_count, view.daily_sales.to_bits()), (0, 0));
    assert_eq!(ports.store.menu_items(), [view.item]);
}

#[tokio::test]
async fn invalid_input_stores_nothing() {
    let ports = KitchenPorts::default();

    let result = created(&ports, " ").await;

    assert_eq!(
        result,
        Err(MenuError::InvalidInput(vec![MenuFieldError::NameRequired]))
    );
    assert_eq!(ports.store.menu_items().len(), 0);
}

#[tokio::test]
async fn a_name_already_used_is_refused_but_free_in_another_business() {
    let ports = KitchenPorts::default();
    ports
        .store
        .seed_menu(sample_menu(kitchen_owner(2).business_id, 9, "Teh Tarik"));
    created(&ports, "Cappuccino").await.unwrap();

    assert_eq!(
        created(&ports, "CAPPUCCINO").await,
        Err(MenuError::NameTaken)
    );
    assert!(created(&ports, "Teh Tarik").await.is_ok());
}

#[tokio::test]
async fn the_menu_stops_growing_at_its_limit() {
    let ports = KitchenPorts::default();
    for number in 0..MAX_MENU_ITEMS {
        let name = format!("Menu {number}");
        ports.store.seed_menu(sample_menu(
            kitchen_owner(1).business_id,
            number as u128 + 1,
            &name,
        ));
    }

    assert_eq!(created(&ports, "Satu Lagi").await, Err(MenuError::Full));
}

#[tokio::test]
async fn a_store_failure_surfaces() {
    let ports = KitchenPorts::default();
    ports.store.fail_with(StorageError::Unavailable);

    assert_eq!(
        created(&ports, "Cappuccino").await,
        Err(MenuError::Infrastructure(StorageError::Unavailable))
    );
}
