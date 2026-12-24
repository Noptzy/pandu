use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{IdempotencyStore, KeptAnswer, KeptRequest, RequestTicket, StaleBefore};
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, DatabaseTransaction, DbErr,
    EntityTrait, QueryFilter, TryInsertResult,
};

use crate::db::business_scope::in_business_tx;
use crate::db::entities::idempotency_key::{ActiveModel, Column, Entity, Model};
use crate::db::map_db_err::map_db_err;

const UNREADABLE_ANSWER: &str = "jawaban tersimpan tidak terbaca";

#[derive(Clone)]
pub struct SeaOrmIdempotencyStore {
    db: DatabaseConnection,
}

impl SeaOrmIdempotencyStore {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn corrupt() -> StorageError {
    StorageError::Corrupt(UNREADABLE_ANSWER.to_owned())
}

fn to_kept(row: Model) -> Result<KeptRequest, StorageError> {
    let answer = row
        .status
        .map(|status| {
            Ok(KeptAnswer {
                status: u16::try_from(status).map_err(|_| corrupt())?,
                content_type: row.content_type,
                body: row.body.unwrap_or_default(),
            })
        })
        .transpose()?;
    Ok(KeptRequest {
        request_hash: row.request_hash,
        answer,
    })
}

async fn delete_stale(
    tx: &DatabaseTransaction,
    ticket: &RequestTicket,
    stale: StaleBefore,
) -> Result<(), DbErr> {
    let unanswered = Condition::all()
        .add(Column::Status.is_null())
        .add(Column::CreatedAt.lte(stale.unanswered.fixed_offset()));
    Entity::delete_many()
        .filter(Column::BusinessId.eq(ticket.business_id))
        .filter(
            Condition::any()
                .add(Column::CreatedAt.lte(stale.answered.fixed_offset()))
                .add(unanswered),
        )
        .exec(tx)
        .await
        .map(|_| ())
}

async fn insert_once(
    tx: &DatabaseTransaction,
    ticket: &RequestTicket,
    now: DateTime<Utc>,
) -> Result<bool, DbErr> {
    let taken = OnConflict::columns([Column::BusinessId, Column::Key])
        .do_nothing()
        .to_owned();
    let row = ActiveModel {
        business_id: Set(ticket.business_id),
        key: Set(ticket.key),
        request_hash: Set(ticket.request_hash.clone()),
        created_at: Set(now.fixed_offset()),
        ..Default::default()
    };
    let outcome = Entity::insert(row)
        .on_conflict(taken)
        .do_nothing()
        .exec_without_returning(tx)
        .await?;
    Ok(matches!(outcome, TryInsertResult::Inserted(rows) if rows > 0))
}

impl IdempotencyStore for SeaOrmIdempotencyStore {
    async fn claim(
        &self,
        ticket: &RequestTicket,
        now: DateTime<Utc>,
        stale: StaleBefore,
    ) -> Result<Option<KeptRequest>, StorageError> {
        let kept = in_business_tx(&self.db, ticket.business_id, |tx| async move {
            delete_stale(&tx, ticket, stale).await?;
            if insert_once(&tx, ticket, now).await? {
                return Ok(None);
            }
            Entity::find_by_id((ticket.business_id, ticket.key))
                .one(tx.as_ref())
                .await
        })
        .await
        .map_err(|error: DbErr| map_db_err(&error))?;
        kept.map(to_kept).transpose()
    }

    async fn keep_answer(
        &self,
        ticket: &RequestTicket,
        answer: &KeptAnswer,
    ) -> Result<(), StorageError> {
        let status = i16::try_from(answer.status).map_err(|_| corrupt())?;
        in_business_tx(&self.db, ticket.business_id, |tx| async move {
            Entity::update_many()
                .set(ActiveModel {
                    status: Set(Some(status)),
                    content_type: Set(answer.content_type.clone()),
                    body: Set(Some(answer.body.clone())),
                    ..Default::default()
                })
                .filter(Column::BusinessId.eq(ticket.business_id))
                .filter(Column::Key.eq(ticket.key))
                .exec(tx.as_ref())
                .await
        })
        .await
        .map(|_| ())
        .map_err(|error| map_db_err(&error))
    }

    async fn release(&self, ticket: &RequestTicket) -> Result<(), StorageError> {
        in_business_tx(&self.db, ticket.business_id, |tx| async move {
            Entity::delete_many()
                .filter(Column::BusinessId.eq(ticket.business_id))
                .filter(Column::Key.eq(ticket.key))
                .filter(Column::Status.is_null())
                .exec(tx.as_ref())
                .await
        })
        .await
        .map(|_| ())
        .map_err(|error| map_db_err(&error))
    }
}
