use pandu_application::menu::{MenuCatalog, MenuError, MenuListInput, MenuUseCases};
use pandu_domain::menu::MenuInput;
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner};

#[tokio::test]
async fn every_call_reaches_the_use_case_of_the_same_name() {
    let ports = KitchenPorts::default();
    let catalog = MenuUseCases::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.clock.clone(),
    );
    let owner = kitchen_owner(1);
    let id = uuid::Uuid::from_u128(9);

    let listed = catalog.list(&owner, MenuListInput::default()).await;
    let created = catalog.create(&owner, MenuInput::default()).await;
    let updated = catalog.update(&owner, id, MenuInput::default()).await;
    let deleted = catalog.delete(&owner, id).await;

    assert_eq!(listed.unwrap().items.len(), 0);
    assert!(matches!(created, Err(MenuError::InvalidInput(_))));
    assert_eq!(updated, Err(MenuError::NotFound));
    assert_eq!(deleted, Err(MenuError::NotFound));
}
