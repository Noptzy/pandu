use pandu_domain::StorageError;
use pandu_domain::menu::{MenuFieldError, MenuWriteError};
use thiserror::Error;

use super::query::MenuQueryIssue;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MenuError {
    #[error("{} isian tidak valid", .0.len())]
    InvalidInput(Vec<MenuFieldError>),
    #[error(transparent)]
    InvalidQuery(#[from] MenuQueryIssue),
    #[error("menu tidak ditemukan")]
    NotFound,
    #[error("nama menu sudah dipakai")]
    NameTaken,
    #[error("daftar menu penuh")]
    Full,
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}

impl From<MenuWriteError> for MenuError {
    fn from(error: MenuWriteError) -> Self {
        match error {
            MenuWriteError::NameTaken => Self::NameTaken,
            MenuWriteError::Missing => Self::NotFound,
            MenuWriteError::Storage(storage) => Self::Infrastructure(storage),
        }
    }
}
