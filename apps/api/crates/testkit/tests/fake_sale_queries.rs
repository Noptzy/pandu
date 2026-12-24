use pandu_domain::sales::{SaleRange, SaleRepository};
use pandu_testkit::FakeKitchenStore;
use pandu_testkit::kitchen_world::{day, kitchen_owner, sample_menu, sample_sale};

#[tokio::test]
async fn pages_copies_and_daily_units_follow_the_sql_ordering() {
    let store = FakeKitchenStore::default();
    let item = sample_menu(kitchen_owner(1).business_id, 1, "Latte");
    store.seed_menu(item.clone());
    store.seed_sale(sample_sale(&item, 10, "2026-12-15", 1));
    store.seed_sale(sample_sale(&item, 11, "2026-12-16", 2));
    store.seed_sale(sample_sale(&item, 12, "2026-12-16", 2));
    let all = SaleRange {
        from: day("2000-01-01"),
        to: day("2026-12-31"),
    };

    let page = store.page(item.business_id, all, 1, 1).await.unwrap();
    let copies = store.redundant(item.business_id).await.unwrap();
    let daily = store
        .daily_units(item.business_id, day("2026-12-16"), day("2026-12-16"))
        .await
        .unwrap();

    assert_eq!(page[0].sale.id.as_u128(), 11);
    assert_eq!(copies[0].sale.id.as_u128(), 12);
    assert_eq!((daily[0].units, daily[0].rows), (4, 2));
    assert_eq!(store.count(item.business_id, all, 2).await, Ok(2));
}
