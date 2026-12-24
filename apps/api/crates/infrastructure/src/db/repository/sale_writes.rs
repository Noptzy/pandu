use pandu_domain::StorageError;
use pandu_domain::sales::Sale;
use pandu_domain::sales::SaleWriteError;
use sea_orm::ActiveValue::Set;
use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, SqlErr};
use uuid::Uuid;

use crate::db::business_scope::in_business_tx;
use crate::db::entities::sale;
use crate::db::map_db_err::map_db_err;

pub const BATCH_SIZE: usize = 1_000;

fn active_model(found: &Sale) -> Result<sale::ActiveModel, StorageError> {
    let quantity = i32::try_from(found.facts.quantity)
        .map_err(|_| StorageError::Corrupt("jumlah penjualan di luar rentang".to_owned()))?;
    Ok(sale::ActiveModel {
        id: Set(found.id),
        business_id: Set(found.business_id),
        menu_item_id: Set(found.facts.menu_item_id),
        sold_on: Set(found.facts.date),
        quantity: Set(quantity),
        revenue: Set(found.facts.revenue),
        created_at: Set(found.created_at.fixed_offset()),
    })
}

fn write_error(error: &DbErr) -> SaleWriteError {
    match error.sql_err() {
        Some(SqlErr::ForeignKeyConstraintViolation(_)) => SaleWriteError::UnknownMenuItem,
        _ => SaleWriteError::Storage(map_db_err(error)),
    }
}

pub async fn insert_sales(db: &DatabaseConnection, sales: &[Sale]) -> Result<(), SaleWriteError> {
    let Some(first) = sales.first() else {
        return Ok(());
    };
    let rows = &sales
        .iter()
        .map(active_model)
        .collect::<Result<Vec<_>, _>>()?;
    in_business_tx(db, first.business_id, |tx| async move {
        for batch in rows.chunks(BATCH_SIZE) {
            sale::Entity::insert_many(batch.iter().cloned())
                .exec_without_returning(tx.as_ref())
                .await?;
        }
        Ok(())
    })
    .await
    .map_err(|error| write_error(&error))
}

pub async fn delete_sales(
    db: &DatabaseConnection,
    business_id: Uuid,
    ids: &[Uuid],
) -> Result<u64, StorageError> {
    in_business_tx(db, business_id, |tx| async move {
        let mut removed = 0;
        for batch in ids.chunks(BATCH_SIZE) {
            removed += sale::Entity::delete_many()
                .filter(sale::Column::BusinessId.eq(business_id))
                .filter(sale::Column::Id.is_in(batch.iter().copied()))
                .exec(tx.as_ref())
                .await?
                .rows_affected;
        }
        Ok(removed)
    })
    .await
    .map_err(|error| map_db_err(&error))
}
