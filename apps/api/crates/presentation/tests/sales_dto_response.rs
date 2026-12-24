use pandu_application::sales::DuplicateSales;
use pandu_domain::sales::SaleRecord;
use pandu_presentation::sales::dto::{DuplicateSalesResponse, SaleResponse};
use pandu_testkit::kitchen_world::{sample_menu, sample_sale};
use serde_json::{Value, json};
use uuid::Uuid;

fn record() -> SaleRecord {
    let item = sample_menu(Uuid::from_u128(2), 1, "Cappuccino");
    SaleRecord {
        sale: sample_sale(&item, 7, "2026-12-16", 12),
        product_name: item.fields.name,
    }
}

#[test]
fn a_sale_uses_camel_case_and_hides_the_business() {
    let value = serde_json::to_value(SaleResponse::from(&record())).unwrap();

    let keys: Vec<&String> = value.as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        [
            "createdAt",
            "date",
            "id",
            "menuItemId",
            "productName",
            "quantity",
            "revenue"
        ]
    );
    assert_eq!(value["date"], json!("2026-12-16"));
}

#[test]
fn duplicates_keep_the_exact_count_even_when_the_list_is_shorter() {
    let found = DuplicateSales {
        count: 700,
        rows: vec![record()],
    };

    let value: Value = serde_json::to_value(DuplicateSalesResponse::from(&found)).unwrap();

    assert_eq!(value["count"], 700);
    assert_eq!(value["rows"].as_array().unwrap().len(), 1);
}
