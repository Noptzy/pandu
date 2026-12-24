use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{EmailOutbox, EmailRequest, QueuedEmail};
use sea_orm::sea_query::{LockBehavior, LockType};
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait,
    IntoActiveModel, QueryFilter, QueryOrder, QuerySelect,
};
use uuid::Uuid;

use super::email_outbox_mapper::{decode_request, new_row};
use crate::db::entities::email_outbox;
use crate::db::in_tx::in_tx;
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmEmailOutbox {
    db: DatabaseConnection,
}

impl SeaOrmEmailOutbox {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn lease(
        &self,
        now: DateTime<Utc>,
        leased_until: DateTime<Utc>,
    ) -> Result<Option<email_outbox::Model>, StorageError> {
        in_tx(&self.db, |tx| async move {
            let next = email_outbox::Entity::find()
                .filter(email_outbox::Column::AvailableAt.lte(now.fixed_offset()))
                .order_by_asc(email_outbox::Column::AvailableAt)
                .order_by_asc(email_outbox::Column::Id)
                .lock_with_behavior(LockType::Update, LockBehavior::SkipLocked)
                .one(tx.as_ref())
                .await?;
            let Some(row) = next else {
                return Ok(None);
            };
            let attempts = row.attempts.saturating_add(1);
            let mut leased = row.into_active_model();
            leased.attempts = Set(attempts);
            leased.available_at = Set(leased_until.fixed_offset());
            leased.update(tx.as_ref()).await.map(Some)
        })
        .await
        .map_err(|error| map_db_err(&error))
    }
}

impl EmailOutbox for SeaOrmEmailOutbox {
    async fn enqueue(
        &self,
        id: Uuid,
        request: &EmailRequest,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        email_outbox::Entity::insert(new_row(id, request, now))
            .exec_without_returning(&self.db)
            .await
            .map(|_| ())
            .map_err(|error| map_db_err(&error))
    }

    async fn claim(
        &self,
        now: DateTime<Utc>,
        leased_until: DateTime<Utc>,
    ) -> Result<Option<QueuedEmail>, StorageError> {
        let Some(row) = self.lease(now, leased_until).await? else {
            return Ok(None);
        };
        match decode_request(row.payload) {
            Ok(request) => Ok(Some(QueuedEmail {
                id: row.id,
                request,
                attempts: row.attempts.unsigned_abs(),
            })),
            Err(error) => {
                self.remove(row.id).await?;
                Err(error)
            }
        }
    }

    async fn remove(&self, id: Uuid) -> Result<(), StorageError> {
        email_outbox::Entity::delete_by_id(id)
            .exec(&self.db)
            .await
            .map(|_| ())
            .map_err(|error| map_db_err(&error))
    }

    async fn postpone(&self, id: Uuid, available_at: DateTime<Utc>) -> Result<(), StorageError> {
        email_outbox::Entity::update_many()
            .set(email_outbox::ActiveModel {
                available_at: Set(available_at.fixed_offset()),
                ..Default::default()
            })
            .filter(email_outbox::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .map(|_| ())
            .map_err(|error| map_db_err(&error))
    }
}
