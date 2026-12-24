#![cfg(feature = "integration")]

#[path = "common/account.rs"]
mod account;
#[path = "common/stored_menu.rs"]
mod stored_menu;

use account::{postgres, register};
use pandu_infrastructure::db::entities::menu_item;
use sea_orm::EntityTrait;
use stored_menu::saved_menu;

#[tokio::test]
async fn a_row_reads_back_with_every_column() {
    let postgres = postgres().await;
    let business = register(&postgres, "rani@kopi.id").await;
    let item = saved_menu(&postgres, business, "Cappuccino").await;

    let read = menu_item::Entity::find_by_id(item.id)
        .one(&postgres.admin)
        .await
        .unwrap()
        .unwrap();

    assert_eq!(read.business_id, business);
    assert_eq!(
        (read.name.as_str(), read.category.as_str()),
        ("Cappuccino", "minuman")
    );
    assert_eq!((read.price, read.cost, read.stock), (24_000, 8_000, 4));
    assert_eq!((read.shelf_life_days, read.unit.as_str()), (3, "gelas"));
    assert_eq!(read.created_at, read.updated_at);
}
