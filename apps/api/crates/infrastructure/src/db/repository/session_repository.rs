use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::session::{SESSION_ABSOLUTE_TIMEOUT, SESSION_IDLE_TIMEOUT, Session};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter,
    QuerySelect,
};
use uuid::Uuid;

use crate::db::entities::{business, session};
use crate::db::map_db_err::map_db_err;

#[derive(Clone)]
pub struct SeaOrmSessionRepository {
    db: DatabaseConnection,
}

impl SeaOrmSessionRepository {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    pub async fn insert(&self, token_hash: &str, started: &Session) -> Result<(), StorageError> {
        session::Entity::insert(session::ActiveModel {
            token_hash: Set(token_hash.to_owned()),
            user_id: Set(started.user_id),
            issued_at: Set(started.issued_at.fixed_offset()),
            last_active_at: Set(started.last_active_at.fixed_offset()),
        })
        .exec_without_returning(&self.db)
        .await
        .map(|_| ())
        .map_err(|error| map_db_err(&error))
    }

    pub async fn find(&self, token_hash: &str) -> Result<Option<Session>, StorageError> {
        let found = session::Entity::find_by_id(token_hash)
            .find_also_related(business::Entity)
            .one(&self.db)
            .await
            .map_err(|error| map_db_err(&error))?;
        let Some((row, Some(owned))) = found else {
            return Ok(None);
        };
        Ok(Some(Session {
            user_id: row.user_id,
            business_id: owned.id,
            issued_at: row.issued_at.to_utc(),
            last_active_at: row.last_active_at.to_utc(),
        }))
    }

    pub async fn touch(
        &self,
        token_hash: &str,
        active_at: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        session::Entity::update_many()
            .set(session::ActiveModel {
                last_active_at: Set(active_at.fixed_offset()),
                ..Default::default()
            })
            .filter(session::Column::TokenHash.eq(token_hash))
            .exec(&self.db)
            .await
            .map(|_| ())
            .map_err(|error| map_db_err(&error))
    }

    pub async fn hashes_of(&self, user_id: Uuid) -> Result<Vec<String>, StorageError> {
        session::Entity::find()
            .select_only()
            .column(session::Column::TokenHash)
            .filter(session::Column::UserId.eq(user_id))
            .into_tuple()
            .all(&self.db)
            .await
            .map_err(|error| map_db_err(&error))
    }

    pub async fn delete(&self, token_hashes: Vec<String>) -> Result<(), StorageError> {
        self.delete_where(Condition::all().add(session::Column::TokenHash.is_in(token_hashes)))
            .await
    }

    pub async fn delete_expired(
        &self,
        user_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let idle_since = (now - SESSION_IDLE_TIMEOUT).fixed_offset();
        let issued_before = (now - SESSION_ABSOLUTE_TIMEOUT).fixed_offset();
        let over = Condition::any()
            .add(session::Column::LastActiveAt.lte(idle_since))
            .add(session::Column::IssuedAt.lte(issued_before));
        self.delete_where(
            Condition::all()
                .add(session::Column::UserId.eq(user_id))
                .add(over),
        )
        .await
    }

    async fn delete_where(&self, condition: Condition) -> Result<(), StorageError> {
        session::Entity::delete_many()
            .filter(condition)
            .exec(&self.db)
            .await
            .map(|_| ())
            .map_err(|error| map_db_err(&error))
    }
}
