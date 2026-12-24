use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::menu::{Category, MenuFields, MenuItem, Unit};
use pandu_infrastructure::db::entities::menu_item;
use pandu_infrastructure::db::repository::menu_mapper::{menu_active_model, to_menu_item};
use uuid::Uuid;

fn model() -> menu_item::Model {
    let at = DateTime::<Utc>::from_timestamp(1_797_000_000, 0)
        .unwrap()
        .fixed_offset();
    menu_item::Model {
        id: Uuid::from_u128(1),
        business_id: Uuid::from_u128(2),
        name: "Cappuccino".to_owned(),
        category: "minuman".to_owned(),
        price: 24_000,
        cost: 8_000,
        stock: 4,
        shelf_life_days: 3,
        unit: "gelas".to_owned(),
        created_at: at,
        updated_at: at,
    }
}

#[test]
fn a_row_becomes_a_menu_item_and_back_without_loss() {
    let item = to_menu_item(&model()).unwrap();

    assert_eq!(item.fields.category, Category::Drink);
    assert_eq!(item.fields.unit, Unit::Glass);
    let written = menu_active_model(&item).unwrap();
    assert_eq!(written.stock.unwrap(), 4);
    assert_eq!(written.category.unwrap(), "minuman");
}

#[test]
fn unreadable_stored_values_are_corrupt() {
    let odd_category = menu_item::Model {
        category: "barang".to_owned(),
        ..model()
    };
    let negative_stock = menu_item::Model {
        stock: -1,
        ..model()
    };
    let odd_unit = menu_item::Model {
        unit: "liter".to_owned(),
        ..model()
    };

    for wrong in [odd_category, negative_stock, odd_unit] {
        assert!(matches!(
            to_menu_item(&wrong),
            Err(StorageError::Corrupt(_))
        ));
    }
}

#[test]
fn a_stock_too_large_for_the_column_is_not_truncated() {
    let item = to_menu_item(&model()).unwrap();
    let huge = MenuItem {
        fields: MenuFields {
            stock: u32::MAX,
            ..item.fields.clone()
        },
        ..item
    };

    assert!(matches!(
        menu_active_model(&huge),
        Err(StorageError::Corrupt(_))
    ));
}
