use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::history::{ConversationSummary, StoredTurn};
use super::turn::{NewTurn, PastTurn};
use crate::StorageError;

pub trait ConversationRepository: Send + Sync {
    fn create(
        &self,
        business_id: Uuid,
        id: Uuid,
        at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn exists(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send;

    fn recent(
        &self,
        business_id: Uuid,
        id: Uuid,
        limit: u64,
    ) -> impl Future<Output = Result<Vec<PastTurn>, StorageError>> + Send;

    fn latest(
        &self,
        business_id: Uuid,
        limit: u64,
    ) -> impl Future<Output = Result<Vec<ConversationSummary>, StorageError>> + Send;

    fn turns(
        &self,
        business_id: Uuid,
        id: Uuid,
        limit: u64,
    ) -> impl Future<Output = Result<Vec<StoredTurn>, StorageError>> + Send;

    fn append(
        &self,
        business_id: Uuid,
        turn: &NewTurn,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
