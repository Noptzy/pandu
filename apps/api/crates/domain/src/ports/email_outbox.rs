use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::StorageError;
use crate::user::Email;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailRequest {
    ResetLink { email: Email },
    PasswordChanged { user_id: Uuid },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedEmail {
    pub id: Uuid,
    pub request: EmailRequest,
    pub attempts: u32,
}

pub trait EmailOutbox: Send + Sync {
    fn enqueue(
        &self,
        id: Uuid,
        request: &EmailRequest,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn claim(
        &self,
        now: DateTime<Utc>,
        leased_until: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<QueuedEmail>, StorageError>> + Send;

    fn remove(&self, id: Uuid) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn postpone(
        &self,
        id: Uuid,
        available_at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
