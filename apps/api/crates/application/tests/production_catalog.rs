use pandu_application::production::{
    ProductionCatalog, ProductionError, ProductionUseCases, WeightsInput,
};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner};

#[tokio::test]
async fn every_call_reaches_the_use_case_of_the_same_name() {
    let ports = KitchenPorts::default();
    let catalog = ProductionUseCases::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.production.clone(),
        ports.clock.clone(),
    );
    let owner = kitchen_owner(1);

    let weights = catalog.weights(&owner).await;
    let refused = catalog.set_weights(&owner, WeightsInput::default()).await;
    let priority = catalog.priority(&owner).await;
    let plan = catalog.plan(&owner).await;

    assert_eq!(weights.unwrap().code(), "terlaris");
    assert_eq!(refused, Err(ProductionError::Selection));
    assert_eq!(priority.unwrap().items.len(), 0);
    assert_eq!(plan, Ok(None));
}
