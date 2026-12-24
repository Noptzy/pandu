use pandu_domain::StorageError;
use pandu_domain::area::{CompareError, UnknownProfile};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InvalidInput {
    #[error("profil {0:?} tidak dikenal")]
    UnknownProfile(String),
    #[error("perbandingan butuh 2 sampai 3 area, bukan {0}")]
    AreaCount(usize),
    #[error("area {0} dipilih lebih dari sekali")]
    DuplicateArea(i16),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AreaError {
    #[error(transparent)]
    InvalidInput(#[from] InvalidInput),
    #[error("area {0} tidak ditemukan")]
    NotFound(i16),
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}

impl From<UnknownProfile> for AreaError {
    fn from(error: UnknownProfile) -> Self {
        InvalidInput::UnknownProfile(error.0).into()
    }
}

impl From<CompareError> for AreaError {
    fn from(error: CompareError) -> Self {
        match error {
            CompareError::AreaCount(count) => InvalidInput::AreaCount(count).into(),
            CompareError::BlankName | CompareError::Duplicate(_) => {
                StorageError::Corrupt(error.to_string()).into()
            }
        }
    }
}
