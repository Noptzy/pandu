use pandu_domain::StorageError;
use pandu_domain::business::Business;
use pandu_domain::business::{BusinessRepository, BusinessWriteError};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, SqlErr};
use uuid::Uuid;

use super::business_mapper::{to_active_model, to_business};
use crate::db::entities::{business, user};
use crate::db::in_tx::in_tx;
use crate::db::map_db_err::map_db_err;
use crate::db::tx_error::TxError;

#[derive(Clone)]
pub struct SeaOrmBusinessRepository {
    db: DatabaseConnection,
}

impl SeaOrmBusinessRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn storage(error: &sea_orm::DbErr) -> BusinessWriteError {
    BusinessWriteError::Storage(map_db_err(error))
}

impl BusinessRepository for SeaOrmBusinessRepository {
    async fn find_by_owner(&self, owner_id: Uuid) -> Result<Option<Business>, StorageError> {
        business::Entity::find()
            .filter(business::Column::OwnerId.eq(owner_id))
            .one(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?
            .as_ref()
            .map(to_business)
            .transpose()
    }

    async fn update(&self, business: &Business) -> Result<(), BusinessWriteError> {
        let row = to_active_model(business)?;
        let result = business::Entity::update_many()
            .set(row)
            .filter(business::Column::Id.eq(business.id()))
            .exec(&self.db)
            .await;
        match result {
            Ok(done) if done.rows_affected == 0 => Err(BusinessWriteError::Missing),
            Ok(_) => Ok(()),
            Err(error)
                if matches!(
                    error.sql_err(),
                    Some(SqlErr::ForeignKeyConstraintViolation(_))
                ) =>
            {
                Err(BusinessWriteError::UnknownArea)
            }
            Err(error) => Err(storage(&error)),
        }
    }

    async fn delete_with_account(&self, business: &Business) -> Result<(), BusinessWriteError> {
        in_tx(&self.db, |tx| async move {
            let removed = business::Entity::delete_many()
                .filter(business::Column::Id.eq(business.id()))
                .filter(business::Column::OwnerId.eq(business.owner_id()))
                .exec(tx.as_ref())
                .await?;
            if removed.rows_affected == 0 {
                return Err(TxError::Refused(BusinessWriteError::Missing));
            }
            user::Entity::delete_by_id(business.owner_id())
                .exec(tx.as_ref())
                .await?;
            Ok(())
        })
        .await
        .map_err(|error| error.resolve(storage))
    }
}
