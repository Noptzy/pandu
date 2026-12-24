use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::EmailRequest;
use pandu_domain::user::PasswordHash;
use pandu_domain::user::{PasswordResetRepository, ResetToken};
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter,
    QuerySelect,
};
use uuid::Uuid;

use super::email_outbox_mapper::new_row;
use crate::auth::digest::sha256_hex;
use crate::db::entities::{email_outbox, password_reset, user};
use crate::db::in_tx::in_tx;
use crate::db::map_db_err::map_db_err;
use crate::db::tx_error::TxError;

#[derive(Clone)]
pub struct SeaOrmPasswordResetRepository {
    db: DatabaseConnection,
}

fn digest(token: &ResetToken) -> String {
    sha256_hex(token.expose())
}

fn failed(error: &sea_orm::DbErr) -> StorageError {
    map_db_err(error)
}

impl SeaOrmPasswordResetRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl PasswordResetRepository for SeaOrmPasswordResetRepository {
    async fn issue(
        &self,
        user_id: Uuid,
        token: &ResetToken,
        issued_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        password_reset::Entity::delete_many()
            .filter(password_reset::Column::ExpiresAt.lte(issued_at.fixed_offset()))
            .exec(&self.db)
            .await
            .map_err(|error| failed(&error))?;
        in_tx(&self.db, |tx| async move {
            let owner = user::Entity::find_by_id(user_id)
                .lock_exclusive()
                .one(tx.as_ref())
                .await?;
            if owner.is_none() {
                return Err(TxError::Refused(StorageError::Unavailable));
            }
            password_reset::Entity::update_many()
                .col_expr(
                    password_reset::Column::UsedAt,
                    Expr::value(issued_at.fixed_offset()),
                )
                .filter(password_reset::Column::UserId.eq(user_id))
                .filter(password_reset::Column::UsedAt.is_null())
                .exec(tx.as_ref())
                .await?;
            password_reset::ActiveModel {
                token_hash: Set(digest(token)),
                user_id: Set(user_id),
                expires_at: Set(expires_at.fixed_offset()),
                used_at: Set(None),
                created_at: Set(issued_at.fixed_offset()),
            }
            .insert(tx.as_ref())
            .await?;
            Ok(())
        })
        .await
        .map_err(|error| error.resolve(failed))
    }

    async fn find_pending(
        &self,
        token: &ResetToken,
        now: DateTime<Utc>,
    ) -> Result<Option<Uuid>, StorageError> {
        password_reset::Entity::find()
            .select_only()
            .column(password_reset::Column::UserId)
            .filter(password_reset::Column::TokenHash.eq(digest(token)))
            .filter(password_reset::Column::UsedAt.is_null())
            .filter(password_reset::Column::ExpiresAt.gt(now.fixed_offset()))
            .into_tuple::<Uuid>()
            .one(&self.db)
            .await
            .map_err(|error| failed(&error))
    }

    async fn redeem(
        &self,
        token: &ResetToken,
        password_hash: &PasswordHash,
        notice_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Option<Uuid>, StorageError> {
        in_tx(&self.db, |tx| async move {
            let consumed = password_reset::Entity::update_many()
                .col_expr(
                    password_reset::Column::UsedAt,
                    Expr::value(now.fixed_offset()),
                )
                .filter(password_reset::Column::TokenHash.eq(digest(token)))
                .filter(password_reset::Column::UsedAt.is_null())
                .filter(password_reset::Column::ExpiresAt.gt(now.fixed_offset()))
                .exec_with_returning(tx.as_ref())
                .await?;
            let Some(user_id) = consumed.first().map(|row| row.user_id) else {
                return Ok(None);
            };
            user::Entity::update_many()
                .col_expr(
                    user::Column::PasswordHash,
                    Expr::value(password_hash.as_str()),
                )
                .col_expr(user::Column::UpdatedAt, Expr::value(now.fixed_offset()))
                .filter(user::Column::Id.eq(user_id))
                .exec(tx.as_ref())
                .await?;
            let notice = EmailRequest::PasswordChanged { user_id };
            email_outbox::Entity::insert(new_row(notice_id, &notice, now))
                .exec_without_returning(tx.as_ref())
                .await?;
            Ok(Some(user_id))
        })
        .await
        .map_err(|error| failed(&error))
    }
}
