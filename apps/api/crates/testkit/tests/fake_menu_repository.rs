use pandu_domain::menu::{MenuRepository, MenuWriteError};
use pandu_testkit::FakeKitchenStore;
use pandu_testkit::kitchen_world::{kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn it_keeps_the_database_rules_the_real_repository_has() {
    let store = FakeKitchenStore::default();
    let business = kitchen_owner(1).business_id;
    let item = sample_menu(business, 1, "Latte");
    store.insert(&item).await.unwrap();
    store.seed_sale(sample_sale(&item, 2, "2026-12-16", 1));

    let same_name = store.insert(&sample_menu(business, 3, "LATTE")).await;
    let other_business = store
        .insert(&sample_menu(kitchen_owner(2).business_id, 4, "Latte"))
        .await;
    let ghost = store.update(&sample_menu(business, 9, "Mocha")).await;
    let foreign = store.delete(kitchen_owner(2).business_id, item.id).await;
    let removed = store.delete(business, item.id).await;

    assert_eq!(same_name, Err(MenuWriteError::NameTaken));
    assert_eq!(other_business, Ok(()));
    assert_eq!(ghost, Err(MenuWriteError::Missing));
    assert_eq!((foreign, removed), (Ok(false), Ok(true)));
    assert_eq!(store.stored_sales().len(), 0);
}
