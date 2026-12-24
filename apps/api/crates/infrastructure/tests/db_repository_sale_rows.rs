use chrono::{DateTime, NaiveDate};
use pandu_domain::StorageError;
use pandu_domain::production::DailyUnits;
use pandu_domain::sales::{SaleFacts, SaleRecord};
use pandu_infrastructure::db::repository::sale_rows::{DailyRow, FactsRow, RecordRow};
use uuid::Uuid;

fn date() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()
}

#[test]
fn rows_become_domain_values() {
    let record = SaleRecord::try_from(RecordRow {
        id: Uuid::from_u128(1),
        business_id: Uuid::from_u128(2),
        menu_item_id: Uuid::from_u128(3),
        sold_on: date(),
        quantity: 2,
        revenue: 48_000,
        created_at: DateTime::from_timestamp(0, 0).unwrap().fixed_offset(),
        product_name: "Latte".to_owned(),
    })
    .unwrap();
    let daily = DailyUnits::try_from(DailyRow {
        menu_item_id: Uuid::from_u128(3),
        sold_on: date(),
        units: 9,
        entries: 2,
    })
    .unwrap();

    assert_eq!(record.sale.facts.quantity, 2);
    assert_eq!(record.product_name, "Latte");
    assert_eq!((daily.units, daily.rows), (9, 2));
}

#[test]
fn negative_stored_numbers_are_corrupt() {
    let facts = SaleFacts::try_from(FactsRow {
        menu_item_id: Uuid::from_u128(3),
        sold_on: date(),
        quantity: -1,
        revenue: 0,
    });
    let daily = DailyUnits::try_from(DailyRow {
        menu_item_id: Uuid::from_u128(3),
        sold_on: date(),
        units: -1,
        entries: 1,
    });

    assert!(matches!(facts, Err(StorageError::Corrupt(_))));
    assert!(matches!(daily, Err(StorageError::Corrupt(_))));
}
