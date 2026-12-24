use pandu_domain::StorageError;
use pandu_domain::watchlist::WatchlistItem;
use pandu_domain::watchlist::{Insertion, WatchlistEntry, WatchlistRepository, WatchlistWriter};
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DatabaseTransaction, DbErr, EntityTrait,
    QueryFilter, QueryOrder, TryInsertResult,
};
use uuid::Uuid;

use super::user_names::user_names;
use super::watchlist_mapper::{to_active_model, to_item};
use crate::db::business_scope::in_business_tx;
use crate::db::entities::watchlist_item;
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmWatchlistRepository {
    db: DatabaseConnection,
}

impl SeaOrmWatchlistRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

async fn insert_once<C: ConnectionTrait>(db: &C, item: &WatchlistItem) -> Result<bool, DbErr> {
    let spot = OnConflict::columns([
        watchlist_item::Column::BusinessId,
        watchlist_item::Column::AreaId,
        watchlist_item::Column::Profile,
    ])
    .do_nothing()
    .to_owned();
    let outcome = watchlist_item::Entity::insert(to_active_model(item))
        .on_conflict(spot)
        .do_nothing()
        .exec_without_returning(db)
        .await?;
    Ok(matches!(outcome, TryInsertResult::Inserted(rows) if rows > 0))
}

impl WatchlistRepository for SeaOrmWatchlistRepository {
    async fn list(&self, business_id: Uuid) -> Result<Vec<WatchlistEntry>, StorageError> {
        let rows = in_business_tx(&self.db, business_id, |tx| async move {
            watchlist_item::Entity::find()
                .filter(watchlist_item::Column::BusinessId.eq(business_id))
                .order_by_desc(watchlist_item::Column::CreatedAt)
                .order_by_desc(watchlist_item::Column::Id)
                .all(tx.as_ref())
                .await
        })
        .await
        .map_err(|error| map_db_err(&error))?;
        let ids = rows.iter().map(|row| row.saved_by_user).collect();
        let names = user_names(&self.db, ids).await?;
        rows.into_iter()
            .map(|row| {
                let saved_by_name = names.get(&row.saved_by_user).cloned().unwrap_or_default();
                Ok(WatchlistEntry {
                    item: to_item(row)?,
                    saved_by_name,
                })
            })
            .collect()
    }

    async fn insert(&self, item: &WatchlistItem) -> Result<Insertion, StorageError> {
        let is_new = in_business_tx(&self.db, item.business_id, |tx| async move {
            insert_once(tx.as_ref(), item).await
        })
        .await
        .map_err(|error| map_db_err(&error))?;
        if !is_new {
            return Ok(Insertion::Duplicate);
        }
        let mut names = user_names(&self.db, vec![item.saved_by_user]).await?;
        Ok(Insertion::Saved {
            saved_by_name: names.remove(&item.saved_by_user).unwrap_or_default(),
        })
    }

    async fn delete(&self, business_id: Uuid, id: Uuid) -> Result<bool, StorageError> {
        let done = in_business_tx(&self.db, business_id, |tx| async move {
            watchlist_item::Entity::delete_many()
                .filter(watchlist_item::Column::Id.eq(id))
                .filter(watchlist_item::Column::BusinessId.eq(business_id))
                .exec(tx.as_ref())
                .await
        })
        .await
        .map_err(|error| map_db_err(&error))?;
        Ok(done.rows_affected > 0)
    }
}

impl WatchlistWriter<DatabaseTransaction> for SeaOrmWatchlistRepository {
    async fn insert_within(
        &self,
        unit: &mut DatabaseTransaction,
        item: &WatchlistItem,
    ) -> Result<(), StorageError> {
        insert_once(unit, item)
            .await
            .map(|_| ())
            .map_err(|error| map_db_err(&error))
    }
}
