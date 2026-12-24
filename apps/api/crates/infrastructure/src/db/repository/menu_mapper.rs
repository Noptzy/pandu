use std::str::FromStr;

use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::menu::{Category, MenuFields, MenuItem, Unit};
use sea_orm::ActiveValue::Set;

use crate::db::entities::menu_item;

const UNREADABLE_MENU: &str = "menu tersimpan tidak terbaca";

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_MENU.to_owned())
}

pub fn to_menu_item(model: &menu_item::Model) -> Result<MenuItem, StorageError> {
    Ok(MenuItem {
        id: model.id,
        business_id: model.business_id,
        fields: MenuFields {
            name: model.name.clone(),
            category: Category::from_str(&model.category).map_err(corrupt)?,
            price: model.price,
            cost: model.cost,
            stock: u32::try_from(model.stock).map_err(corrupt)?,
            shelf_life_days: u32::try_from(model.shelf_life_days).map_err(corrupt)?,
            unit: Unit::from_str(&model.unit).map_err(corrupt)?,
        },
        created_at: model.created_at.with_timezone(&Utc),
        updated_at: model.updated_at.with_timezone(&Utc),
    })
}

pub fn menu_active_model(item: &MenuItem) -> Result<menu_item::ActiveModel, StorageError> {
    let fields = &item.fields;
    Ok(menu_item::ActiveModel {
        id: Set(item.id),
        business_id: Set(item.business_id),
        name: Set(fields.name.clone()),
        category: Set(fields.category.as_str().to_owned()),
        price: Set(fields.price),
        cost: Set(fields.cost),
        stock: Set(i32::try_from(fields.stock).map_err(corrupt)?),
        shelf_life_days: Set(i32::try_from(fields.shelf_life_days).map_err(corrupt)?),
        unit: Set(fields.unit.as_str().to_owned()),
        created_at: Set(item.created_at.fixed_offset()),
        updated_at: Set(item.updated_at.fixed_offset()),
    })
}
