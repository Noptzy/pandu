use std::time::Duration;

use thiserror::Error;

use pandu_domain::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InvalidTurn {
    #[error("pesan kosong")]
    EmptyMessage,
    #[error("pesan terlalu panjang")]
    MessageTooLong,
    #[error("jenis usaha tidak dikenal")]
    UnknownProfile,
    #[error("nomor percakapan tidak valid")]
    BadConversation,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AssistantError {
    #[error(transparent)]
    Invalid(#[from] InvalidTurn),
    #[error("percakapan tidak ditemukan")]
    ConversationNotFound,
    #[error("terlalu banyak pesan")]
    RateLimited { retry_after: Duration },
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}
