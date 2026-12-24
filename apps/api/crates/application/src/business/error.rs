use pandu_domain::StorageError;
use pandu_domain::business::{BusinessNameError, UnknownWelcomeOption};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InvalidAnswer {
    #[error(transparent)]
    Name(#[from] BusinessNameError),
    #[error("tahap usaha: {0}")]
    Stage(UnknownWelcomeOption),
    #[error("jenis usaha: {0}")]
    FnbType(UnknownWelcomeOption),
    #[error("pelanggan: {0}")]
    Customer(UnknownWelcomeOption),
    #[error("kisaran harga: {0}")]
    PriceRange(UnknownWelcomeOption),
    #[error("pelanggan terlalu banyak")]
    TooManyCustomers,
    #[error("nomor kecamatan di luar rentang")]
    AreaOutOfRange,
    #[error("kecamatan wajib diisi untuk tahap ini")]
    AreaRequired,
    #[error("kecamatan tidak dipakai untuk tahap ini")]
    AreaNotAllowed,
    #[error("kecamatan tidak ditemukan")]
    UnknownArea,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BusinessError {
    #[error("{} isian tidak valid", .0.len())]
    InvalidInput(Vec<InvalidAnswer>),
    #[error("usaha tidak ditemukan")]
    NotFound,
    #[error("tidak punya akses")]
    Forbidden,
    #[error("nama usaha yang diketik tidak sama")]
    ConfirmMismatch,
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}
