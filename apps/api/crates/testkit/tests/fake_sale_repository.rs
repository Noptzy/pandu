use pandu_domain::StorageError;
use pandu_domain::sales::{SaleRepository, SaleWriteError};
use pandu_testkit::FakeKitchenStore;
use pandu_testkit::kitchen_world::{kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn inserts_are_all_or_nothing_and_deletes_are_scoped() {
    let store = FakeKitchenStore::default();
    let mine = sample_menu(kitchen_owner(1).business_id, 1, "Latte");
    store.seed_menu(mine.clone());
    let good = sample_sale(&mine, 2, "2026-12-16", 1);
    let mut unknown = sample_sale(&mine, 3, "2026-12-16", 1);
    unknown.facts.menu_item_id = uuid::Uuid::from_u128(99);

    let mixed = store.insert(&[good, unknown]).await;
    assert_eq!(mixed, Err(SaleWriteError::UnknownMenuItem));
    assert_eq!(store.stored_sales().len(), 0);

    store.fail_inserts_with(StorageError::Unavailable);
    assert_eq!(
        store.insert(&[good]).await,
        Err(SaleWriteError::Storage(StorageError::Unavailable))
    );
    assert_eq!(store.insert(&[good]).await, Ok(()));
    assert_eq!(
        store.delete(kitchen_owner(2).business_id, &[good.id]).await,
        Ok(0)
    );
    assert_eq!(store.delete(mine.business_id, &[good.id]).await, Ok(1));
}
