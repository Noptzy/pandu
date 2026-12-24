use chrono::{TimeZone, Utc};
use pandu_application::production::{GetPriorityUseCase, PriorityReport, ProductionError};
use pandu_domain::StorageError;
use pandu_domain::production::ProductionNote;
use pandu_testkit::kitchen_world::{KitchenPorts, day, kitchen_owner, sample_menu, sample_sale};

async fn report(ports: &KitchenPorts) -> Result<PriorityReport, ProductionError> {
    GetPriorityUseCase::new(
        ports.store.clone(),
        ports.store.clone(),
        ports.production.clone(),
        ports.clock.clone(),
    )
    .execute(&kitchen_owner(1))
    .await
}

fn seeded() -> KitchenPorts {
    let ports = KitchenPorts::default();
    let mine = sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino");
    let theirs = sample_menu(kitchen_owner(2).business_id, 2, "Latte");
    ports.store.seed_menu(mine.clone());
    ports.store.seed_menu(theirs.clone());
    ports
        .store
        .seed_sale(sample_sale(&mine, 10, "2026-12-17", 20));
    ports
        .store
        .seed_sale(sample_sale(&mine, 11, "2026-11-19", 20));
    ports
        .store
        .seed_sale(sample_sale(&mine, 12, "2026-11-18", 900));
    ports
        .store
        .seed_sale(sample_sale(&theirs, 13, "2026-12-17", 50));
    ports
}

#[tokio::test]
async fn it_reads_the_last_thirty_jakarta_days_and_plans_for_tomorrow() {
    let ports = seeded();
    ports
        .clock
        .set(Utc.with_ymd_and_hms(2026, 12, 17, 17, 0, 0).unwrap());

    let found = report(&ports).await.unwrap();

    assert_eq!(found.plan_date, day("2026-12-19"));
    assert_eq!(found.sales_rows, 2);
    assert_eq!(found.items.len(), 1);
    assert!((found.items[0].daily_sales - 20.0).abs() < 1e-9);
    assert_eq!(found.items[0].quantity, 19);
    assert_eq!(found.total_quantity(), 19);
    assert_eq!(found.setting.code(), "terlaris");
}

#[tokio::test]
async fn an_empty_menu_and_a_failing_store_are_told_apart() {
    let ports = KitchenPorts::default();

    let empty = report(&ports).await.unwrap();
    ports.store.fail_with(StorageError::Unavailable);
    let failed = report(&ports).await;

    assert_eq!(empty.items.len(), 0);
    assert_eq!(empty.sales_rows, 0);
    assert_eq!(
        failed,
        Err(ProductionError::Infrastructure(StorageError::Unavailable))
    );
}

#[tokio::test]
async fn unsold_menus_and_stock_that_outlasts_its_shelf_life_get_nothing_to_make() {
    let ports = KitchenPorts::default();
    let business = kitchen_owner(1).business_id;
    let mut piled = sample_menu(business, 1, "Dessert Box");
    piled.fields.stock = 500;
    let untouched = sample_menu(business, 2, "Air Mineral");
    ports.store.seed_menu(piled.clone());
    ports.store.seed_menu(untouched);
    let before = report(&ports).await.unwrap();
    ports
        .store
        .seed_sale(sample_sale(&piled, 10, "2026-12-17", 6));

    let after = report(&ports).await.unwrap();

    assert_eq!((before.items.len(), before.total_quantity()), (2, 0));
    assert_eq!(after.items[0].name, "Dessert Box");
    assert!(matches!(
        after.items[0].note,
        Some(ProductionNote::StockOutlastsShelfLife { stock: 500, .. })
    ));
    assert_eq!(after.items[1].note, Some(ProductionNote::NoSalesYet));
    assert_eq!(after.total_quantity(), 0);
}
