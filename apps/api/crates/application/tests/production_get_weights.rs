use chrono::Utc;
use pandu_application::production::{GetWeightsUseCase, ProductionError};
use pandu_domain::StorageError;
use pandu_domain::production::{Preset, ProductionRepository, WeightSetting};
use pandu_testkit::kitchen_world::{KitchenPorts, kitchen_owner};

#[tokio::test]
async fn the_default_applies_until_the_business_saves_its_own() {
    let ports = KitchenPorts::default();
    let get = GetWeightsUseCase::new(ports.production.clone());
    let saved = WeightSetting::Preset(Preset::Profit);

    let before = get.execute(&kitchen_owner(1)).await.unwrap();
    ports
        .production
        .save_weights(kitchen_owner(1).business_id, &saved, Utc::now())
        .await
        .unwrap();

    assert_eq!(before, WeightSetting::default());
    assert_eq!(get.execute(&kitchen_owner(1)).await, Ok(saved));
    assert_eq!(
        get.execute(&kitchen_owner(2)).await,
        Ok(WeightSetting::default())
    );
}

#[tokio::test]
async fn an_unreachable_store_is_not_replaced_by_the_default() {
    let ports = KitchenPorts::default();
    ports.production.fail_with(StorageError::Unavailable);

    assert_eq!(
        GetWeightsUseCase::new(ports.production.clone())
            .execute(&kitchen_owner(1))
            .await,
        Err(ProductionError::Infrastructure(StorageError::Unavailable))
    );
}
