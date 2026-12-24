use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::conversation::{
    ConversationRepository, ConversationSummary, NewTurn, PastTurn, StoredTurn,
};
use sea_orm::ActiveValue::Set;
use sea_orm::{
    ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use uuid::Uuid;

use super::conversation_reads::{stored_turns, summaries};
use super::conversation_rows::{latest_rows, turn_rows};
use super::conversation_writes::{TurnRecord, insert_turn};
use crate::db::business_scope::in_business_tx;
use crate::db::entities::{assistant_conversation, assistant_turn};
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmConversationRepository {
    db: DatabaseConnection,
}

impl SeaOrmConversationRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl ConversationRepository for SeaOrmConversationRepository {
    async fn create(
        &self,
        business_id: Uuid,
        id: Uuid,
        at: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let row = &assistant_conversation::ActiveModel {
            id: Set(id),
            business_id: Set(business_id),
            created_at: Set(at.fixed_offset()),
            updated_at: Set(at.fixed_offset()),
        };
        in_business_tx(&self.db, business_id, |tx| async move {
            assistant_conversation::Entity::insert(row.clone())
                .exec_without_returning(tx.as_ref())
                .await
        })
        .await
        .map(|_| ())
        .map_err(|error| map_db_err(&error))
    }

    async fn exists(&self, business_id: Uuid, id: Uuid) -> Result<bool, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            assistant_conversation::Entity::find_by_id(id)
                .filter(assistant_conversation::Column::BusinessId.eq(business_id))
                .count(tx.as_ref())
                .await
        })
        .await
        .map(|found| found > 0)
        .map_err(|error| map_db_err(&error))
    }

    async fn recent(
        &self,
        business_id: Uuid,
        id: Uuid,
        limit: u64,
    ) -> Result<Vec<PastTurn>, StorageError> {
        if !self.exists(business_id, id).await? {
            return Ok(Vec::new());
        }
        let rows = assistant_turn::Entity::find()
            .filter(assistant_turn::Column::ConversationId.eq(id))
            .order_by_desc(assistant_turn::Column::CreatedAt)
            .order_by_desc(assistant_turn::Column::Id)
            .limit(limit)
            .all(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?;
        Ok(rows
            .into_iter()
            .rev()
            .map(|row| PastTurn {
                question: row.question,
                answer: row.answer,
            })
            .collect())
    }

    async fn latest(
        &self,
        business_id: Uuid,
        limit: u64,
    ) -> Result<Vec<ConversationSummary>, StorageError> {
        in_business_tx(&self.db, business_id, |tx| async move {
            latest_rows(&tx, business_id, limit).await
        })
        .await
        .map(summaries)
        .map_err(|error| map_db_err(&error))
    }

    async fn turns(
        &self,
        business_id: Uuid,
        id: Uuid,
        limit: u64,
    ) -> Result<Vec<StoredTurn>, StorageError> {
        if !self.exists(business_id, id).await? {
            return Ok(Vec::new());
        }
        let rows = in_business_tx(&self.db, business_id, |tx| async move {
            turn_rows(&tx, business_id, id, limit).await
        })
        .await
        .map_err(|error| map_db_err(&error))?;
        stored_turns(rows)
    }

    async fn append(&self, business_id: Uuid, turn: &NewTurn) -> Result<(), StorageError> {
        let record = &TurnRecord::of(turn)?;
        in_business_tx(&self.db, business_id, |tx| async move {
            insert_turn(&tx, record).await
        })
        .await
        .map_err(|error| map_db_err(&error))
    }
}
