use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::StorageError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestTicket {
    pub business_id: Uuid,
    pub key: Uuid,
    pub request_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptAnswer {
    pub status: u16,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptRequest {
    pub request_hash: String,
    pub answer: Option<KeptAnswer>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaleBefore {
    pub answered: DateTime<Utc>,
    pub unanswered: DateTime<Utc>,
}

pub trait IdempotencyStore: Send + Sync {
    fn claim(
        &self,
        ticket: &RequestTicket,
        now: DateTime<Utc>,
        stale: StaleBefore,
    ) -> impl Future<Output = Result<Option<KeptRequest>, StorageError>> + Send;

    fn keep_answer(
        &self,
        ticket: &RequestTicket,
        answer: &KeptAnswer,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn release(
        &self,
        ticket: &RequestTicket,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
