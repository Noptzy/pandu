use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StorageError {
    #[error("penyimpanan tidak bisa dijangkau")]
    Unavailable,
    #[error("data tersimpan tidak valid: {0}")]
    Corrupt(String),
}
