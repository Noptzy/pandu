use chrono::{DateTime, TimeZone, Utc};
use pandu_domain::menu::{Category, MenuFields, MenuItem, Unit};
use uuid::Uuid;

pub fn instant() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 1, 8, 0, 0)
        .single()
        .expect("a valid time")
}

pub fn menu(id: u128, name: &str, price: i64, cost: i64, stock: u32, shelf: u32) -> MenuItem {
    let fields = MenuFields {
        name: name.to_owned(),
        category: Category::Drink,
        price,
        cost,
        stock,
        shelf_life_days: shelf,
        unit: Unit::Glass,
    };
    MenuItem::create(Uuid::from_u128(id), Uuid::from_u128(1), fields, instant())
}
