use pandu_application::sales::{DIGEST_ITEMS, SalesDigestUseCase};
use pandu_testkit::decision_world::owner;
use pandu_testkit::kitchen_world::{KitchenPorts, day, sample_menu, sample_sale};

#[tokio::test]
async fn only_the_last_thirty_days_count_and_the_list_is_bounded() {
    let ports = KitchenPorts::default();
    let business = owner(1).business_id;
    for number in 1..=12 {
        let item = sample_menu(business, number, &format!("Menu {number:02}"));
        ports.store.seed_menu(item.clone());
        let quantity = u32::try_from(number).unwrap();
        let sale = sample_sale(&item, 100 + number, "2026-12-10", quantity);
        ports.store.seed_sale(sale);
        let old = sample_sale(&item, 200 + number, "2026-11-18", 500);
        ports.store.seed_sale(old);
    }
    let digest = SalesDigestUseCase::new(ports.store.clone(), ports.store, ports.clock);

    let found = digest.execute(&owner(1)).await.unwrap();

    assert_eq!(
        (found.from, found.to),
        (day("2026-11-19"), day("2026-12-18"))
    );
    assert_eq!(found.units, 78);
    assert_eq!(found.rows, 12);
    assert_eq!(found.sold_menus, 12);
    assert_eq!(found.best.len(), DIGEST_ITEMS);
    assert_eq!(found.best[0].name, "Menu 12");
}

#[tokio::test]
async fn a_business_without_sales_gets_zeroes() {
    let ports = KitchenPorts::default();
    let digest = SalesDigestUseCase::new(ports.store.clone(), ports.store, ports.clock);

    let found = digest.execute(&owner(1)).await.unwrap();

    assert_eq!((found.units, found.revenue, found.duplicates), (0, 0, 0));
    assert_eq!(found.best, []);
}
