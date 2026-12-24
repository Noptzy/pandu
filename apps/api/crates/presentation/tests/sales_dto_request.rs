use pandu_application::sales::{SaleInput, SaleListInput};
use pandu_presentation::sales::dto::{CreateSaleRequest, SaleListQuery};
use serde_json::json;

#[test]
fn the_camel_case_fields_reach_the_use_case_unchanged() {
    let request: CreateSaleRequest = serde_json::from_value(json!({
        "date": "2026-12-16", "menuItemId": "abc", "quantity": -1, "revenue": 5
    }))
    .unwrap();
    let query: SaleListQuery =
        serde_json::from_value(json!({"pageSize": 20, "from": "2026-12-01"})).unwrap();

    assert_eq!(
        SaleInput::from(request),
        SaleInput {
            date: Some("2026-12-16".to_owned()),
            menu_item_id: Some("abc".to_owned()),
            quantity: Some(-1),
            revenue: Some(5),
        }
    );
    let input = SaleListInput::from(query);
    assert_eq!((input.page_size, input.page), (Some(20), None));
    assert_eq!(input.from.as_deref(), Some("2026-12-01"));
}

#[test]
fn a_fraction_is_not_a_quantity() {
    let found = serde_json::from_value::<CreateSaleRequest>(json!({"quantity": 1.5}));

    assert!(found.is_err());
}
