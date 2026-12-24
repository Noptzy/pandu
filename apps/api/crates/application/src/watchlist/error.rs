use thiserror::Error;

use pandu_domain::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum InvalidItem {
    #[error("jenis usaha tidak dikenal")]
    UnknownProfile,
    #[error("kecamatan tidak ditemukan")]
    UnknownArea,
    #[error("catatan terlalu panjang")]
    NoteTooLong,
    #[error("catatan berisi karakter yang tidak bisa ditampilkan")]
    NoteControlCharacter,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WatchlistError {
    #[error("{} isian tidak valid", .0.len())]
    InvalidInput(Vec<InvalidItem>),
    #[error("incaran tidak ditemukan")]
    NotFound,
    #[error("area ini sudah ada di daftar incaran")]
    AlreadySaved,
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}
