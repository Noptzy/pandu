use pandu_application::sales::{
    ImportError, SaleListInput, SalesCatalog, SalesError, SalesUseCases,
};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner};

#[tokio::test]
async fn every_call_reaches_the_use_case_of_the_same_name() {
    let ports = KitchenPorts::default();
    let catalog = SalesUseCases::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.reader.clone(),
        ports.previews.clone(),
        ports.clock.clone(),
    );
    let owner = kitchen_owner(1);

    let listed = catalog.list(&owner, SaleListInput::default()).await;
    let duplicates = catalog.duplicates(&owner).await;
    let deleted = catalog.delete(&owner, uuid::Uuid::from_u128(9)).await;
    let imported = catalog.commit(&owner, "token".to_owned()).await;

    assert_eq!(listed.unwrap().info.total_items, 0);
    assert_eq!(duplicates.unwrap().count, 0);
    assert_eq!(deleted, Err(SalesError::NotFound));
    assert_eq!(imported, Err(SalesError::Import(ImportError::UnknownToken)));
}
