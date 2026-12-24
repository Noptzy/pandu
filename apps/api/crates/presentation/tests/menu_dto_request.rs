use pandu_application::menu::MenuListInput;
use pandu_domain::menu::MenuInput;
use pandu_presentation::menu::dto::{CreateMenuItemRequest, MenuListQuery, UpdateMenuItemRequest};
use serde_json::json;

#[test]
fn camel_case_fields_reach_the_use_case() {
    let created: CreateMenuItemRequest =
        serde_json::from_value(json!({"name": "Teh", "shelfLifeDays": 2})).unwrap();
    let updated: UpdateMenuItemRequest = serde_json::from_value(json!({"stock": 0})).unwrap();
    let query: MenuListQuery =
        serde_json::from_value(json!({"pageSize": 50, "sort": "margin"})).unwrap();

    assert_eq!(
        MenuInput::from(created),
        MenuInput {
            name: Some("Teh".to_owned()),
            shelf_life_days: Some(2),
            ..MenuInput::default()
        }
    );
    assert_eq!(MenuInput::from(updated).stock, Some(0));
    let input = MenuListInput::from(query);
    assert_eq!(input.page_size, Some(50));
    assert_eq!(input.sort.as_deref(), Some("margin"));
}

#[test]
fn money_written_as_text_is_refused_at_the_door() {
    let found = serde_json::from_value::<CreateMenuItemRequest>(json!({"price": "12000"}));

    assert!(found.is_err());
}
