use pandu_application::menu::{MenuItemView, MenuPage};
use pandu_application::paging::PageRequest;
use pandu_presentation::menu::dto::{MenuItemResponse, MenuListEnvelope};
use pandu_testkit::kitchen_world::sample_menu;
use serde_json::{Value, json};
use uuid::Uuid;

#[test]
fn an_item_is_written_with_its_codes_and_figures() {
    let view = MenuItemView {
        item: sample_menu(Uuid::from_u128(2), 1, "Cappuccino"),
        sales_count: 3,
        daily_sales: 2.5,
    };

    let value: Value = serde_json::to_value(MenuItemResponse::from(&view)).unwrap();

    assert_eq!(value["category"], "minuman");
    assert_eq!(value["unit"], "gelas");
    assert_eq!(value["salesCount"], 3);
    assert_eq!(value["dailySales"], json!(2.5));
    assert!(value.get("businessId").is_none());
}

#[test]
fn a_list_carries_the_page_information() {
    let page = MenuPage {
        items: Vec::new(),
        info: PageRequest::new(None, None).unwrap().info(0, false),
    };

    let value = serde_json::to_value(MenuListEnvelope::from(&page)).unwrap();

    assert_eq!(value["data"], json!([]));
    assert_eq!(value["meta"]["totalPages"], 0);
}
