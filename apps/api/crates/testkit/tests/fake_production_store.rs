use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::production::ProductionRepository;
use pandu_domain::production::{Preset, WeightSetting};
use pandu_testkit::FakeProductionStore;
use uuid::Uuid;

#[tokio::test]
async fn weights_are_kept_per_business_and_failures_can_be_injected() {
    let store = FakeProductionStore::default();
    let setting = WeightSetting::Preset(Preset::Profit);
    store
        .save_weights(Uuid::from_u128(1), &setting, Utc::now())
        .await
        .unwrap();

    assert_eq!(store.saved_weights(Uuid::from_u128(1)), Some(setting));
    assert_eq!(store.find_weights(Uuid::from_u128(2)).await, Ok(None));
    store.fail_with(StorageError::Unavailable);
    assert_eq!(
        store.latest_plan(Uuid::from_u128(1)).await,
        Err(StorageError::Unavailable)
    );
    assert_eq!(store.plans().len(), 0);
}
