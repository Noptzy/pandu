use pandu_domain::StorageError;
use pandu_domain::menu::MenuItem;
use pandu_domain::menu::{MenuRepository, MenuWriteError};
use sea_orm::{
    ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, SqlErr,
};
use uuid::Uuid;

use super::menu_mapper::{menu_active_model, to_menu_item};
use crate::db::business_scope::in_business_tx;
use crate::db::entities::menu_item;
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmMenuRepository {
    db: DatabaseConnection,
}

impl SeaOrmMenuRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn write_error(error: &DbErr) -> MenuWriteError {
    match error.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => MenuWriteError::NameTaken,
        Some(SqlErr::ForeignKeyConstraintViolation(_)) => MenuWriteError::Missing,
        _ => MenuWriteError::Storage(map_db_err(error)),
    }
}

impl MenuRepository for SeaOrmMenuRepository {
    async fn list(&self, business_id: Uuid) -> Result<Vec<MenuItem>, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            menu_item::Entity::find()
                .filter(menu_item::Column::BusinessId.eq(business_id))
                .order_by_asc(menu_item::Column::Name)
                .order_by_asc(menu_item::Column::Id)
                .all(tx.as_ref())
                .await
        })
        .await
        .map_err(|error| map_db_err(&error))?
        .iter()
        .map(to_menu_item)
        .collect()
    }

    async fn find(&self, business_id: Uuid, id: Uuid) -> Result<Option<MenuItem>, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            menu_item::Entity::find_by_id(id)
                .filter(menu_item::Column::BusinessId.eq(business_id))
                .one(tx.as_ref())
                .await
        })
        .await
        .map_err(|error| map_db_err(&error))?
        .as_ref()
        .map(to_menu_item)
        .transpose()
    }

    async fn insert(&self, item: &MenuItem) -> Result<(), MenuWriteError> {
        let row = &menu_active_model(item)?;
        in_business_tx(&self.db, item.business_id, |tx| async move {
            menu_item::Entity::insert(row.clone())
                .exec_without_returning(tx.as_ref())
                .await
        })
        .await
        .map(|_| ())
        .map_err(|error| write_error(&error))
    }

    async fn update(&self, item: &MenuItem) -> Result<(), MenuWriteError> {
        let row = &menu_active_model(item)?;
        let done = in_business_tx(&self.db, item.business_id, |tx| async move {
            menu_item::Entity::update_many()
                .set(row.clone())
                .filter(menu_item::Column::Id.eq(item.id))
                .filter(menu_item::Column::BusinessId.eq(item.business_id))
                .exec(tx.as_ref())
                .await
        })
        .await
        .map_err(|error| write_error(&error))?;
        if done.rows_affected == 0 {
            return Err(MenuWriteError::Missing);
        }
        Ok(())
    }

    async fn delete(&self, business_id: Uuid, id: Uuid) -> Result<bool, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            menu_item::Entity::delete_many()
                .filter(menu_item::Column::Id.eq(id))
                .filter(menu_item::Column::BusinessId.eq(business_id))
                .exec(tx.as_ref())
                .await
        })
        .await
        .map(|done| done.rows_affected > 0)
        .map_err(|error| map_db_err(&error))
    }
}
