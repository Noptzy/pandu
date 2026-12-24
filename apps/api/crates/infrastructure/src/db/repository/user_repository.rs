use pandu_domain::StorageError;
use pandu_domain::user::Email;
use pandu_domain::user::{Account, RegisterError, UserRepository};
use sea_orm::sea_query::{Expr, Func};
use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, SqlErr};
use uuid::Uuid;

use super::account_mapper::{to_account, to_user_active_model};
use super::business_mapper::to_active_model;
use crate::db::entities::{business, user};
use crate::db::in_tx::in_tx;
use crate::db::map_db_err::map_db_err;
use crate::db::tx_error::TxError;

#[derive(Clone)]
pub struct SeaOrmUserRepository {
    db: DatabaseConnection,
}

impl SeaOrmUserRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn find_one(
        &self,
        filter: sea_orm::sea_query::SimpleExpr,
    ) -> Result<Option<Account>, StorageError> {
        user::Entity::find()
            .find_also_related(business::Entity)
            .filter(filter)
            .one(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?
            .map(to_account)
            .transpose()
    }
}

fn refused_when_taken(error: DbErr) -> TxError<RegisterError> {
    match error.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => TxError::Refused(RegisterError::EmailTaken),
        _ => TxError::Database(error),
    }
}

impl UserRepository for SeaOrmUserRepository {
    async fn register(&self, account: &Account) -> Result<(), RegisterError> {
        let user_row = &to_user_active_model(&account.user);
        let business_row = &to_active_model(&account.business)?;
        in_tx(&self.db, |tx| async move {
            user::Entity::insert(user_row.clone())
                .exec(tx.as_ref())
                .await
                .map_err(refused_when_taken)?;
            business::Entity::insert(business_row.clone())
                .exec(tx.as_ref())
                .await?;
            Ok(())
        })
        .await
        .map_err(|error: TxError<RegisterError>| {
            error.resolve(|cause| RegisterError::Storage(map_db_err(cause)))
        })
    }

    async fn remove(&self, user_id: Uuid) -> Result<(), StorageError> {
        user::Entity::delete_by_id(user_id)
            .exec(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?;
        Ok(())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<Account>, StorageError> {
        let lowered = Func::lower(Expr::col(user::Column::Email));
        self.find_one(Expr::expr(lowered).eq(email.normalized()))
            .await
    }

    async fn find_by_id(&self, user_id: Uuid) -> Result<Option<Account>, StorageError> {
        self.find_one(user::Column::Id.eq(user_id)).await
    }
}
