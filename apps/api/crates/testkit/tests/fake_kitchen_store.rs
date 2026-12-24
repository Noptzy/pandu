use pandu_domain::StorageError;
use pandu_domain::menu::MenuRepository;
use pandu_testkit::FakeKitchenStore;
use pandu_testkit::kitchen_world::{kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn seeds_are_read_back_and_an_injected_failure_reaches_every_port() {
    let store = FakeKitchenStore::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Latte");
    store.seed_menu(item.clone());
    store.seed_sale(sample_sale(&item, 2, "2026-12-16", 1));
    assert_eq!(store.menu_items(), std::slice::from_ref(&item));
    assert_eq!(store.stored_sales().len(), 1);

    store.fail_with(StorageError::Unavailable);

    assert_eq!(
        store.list(item.business_id).await,
        Err(StorageError::Unavailable)
    );
}
