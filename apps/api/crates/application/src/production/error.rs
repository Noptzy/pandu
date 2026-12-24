use pandu_domain::StorageError;
use pandu_domain::production::{Criterion, PriorityError, WeightError};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProductionError {
    #[error("pilih salah satu: pilihan bobot atau bobot sendiri")]
    Selection,
    #[error("pilihan bobot tidak dikenal")]
    UnknownPreset,
    #[error("bobot {} belum diisi", .0.code())]
    MissingWeight(Criterion),
    #[error(transparent)]
    InvalidWeights(#[from] WeightError),
    #[error("belum ada menu")]
    NoMenu,
    #[error("tidak ada menu yang perlu diproduksi")]
    NothingToProduce,
    #[error(transparent)]
    Calculation(#[from] PriorityError),
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}
