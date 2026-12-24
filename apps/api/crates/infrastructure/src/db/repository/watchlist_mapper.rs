use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::watchlist::{WatchlistItem, WatchlistNote};
use sea_orm::ActiveValue::Set;

use crate::db::entities::watchlist_item;

const UNREADABLE_ITEM: &str = "incaran tersimpan tidak terbaca";

fn corrupt<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_ITEM.to_owned())
}

pub fn to_item(model: watchlist_item::Model) -> Result<WatchlistItem, StorageError> {
    let note = match model.note {
        Some(raw) => WatchlistNote::parse(&raw).map_err(corrupt)?,
        None => None,
    };
    Ok(WatchlistItem {
        id: model.id,
        business_id: model.business_id,
        area_id: model.area_id,
        profile: model.profile.parse().map_err(corrupt)?,
        note,
        saved_by: model.saved_by.parse().map_err(corrupt)?,
        saved_by_user: model.saved_by_user,
        created_at: model.created_at.with_timezone(&Utc),
    })
}

#[must_use]
pub fn to_active_model(item: &WatchlistItem) -> watchlist_item::ActiveModel {
    watchlist_item::ActiveModel {
        id: Set(item.id),
        business_id: Set(item.business_id),
        area_id: Set(item.area_id),
        profile: Set(item.profile.as_str().to_owned()),
        note: Set(item.note.as_ref().map(|note| note.as_str().to_owned())),
        saved_by: Set(item.saved_by.as_str().to_owned()),
        saved_by_user: Set(item.saved_by_user),
        created_at: Set(item.created_at.fixed_offset()),
    }
}
