use pandu_domain::StorageError;
use pandu_domain::ports::SheetError;
use pandu_domain::sales::SaleFieldError;
use thiserror::Error;

use crate::paging::PageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RangeIssue {
    #[error("tanggal awal tidak dikenal")]
    From,
    #[error("tanggal akhir tidak dikenal")]
    To,
    #[error("tanggal awal melewati tanggal akhir")]
    Order,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ImportError {
    #[error(transparent)]
    Sheet(#[from] SheetError),
    #[error("file tidak berisi penjualan")]
    Empty,
    #[error("kolom tidak lengkap: {}", .0.join(", "))]
    MissingColumns(Vec<&'static str>),
    #[error("pratinjau tidak berlaku")]
    UnknownToken,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SalesError {
    #[error("{} isian tidak valid", .0.len())]
    InvalidInput(Vec<SaleFieldError>),
    #[error(transparent)]
    InvalidRange(#[from] RangeIssue),
    #[error(transparent)]
    InvalidPage(#[from] PageError),
    #[error("penjualan tidak ditemukan")]
    NotFound,
    #[error("menu tidak ada di daftar")]
    UnknownMenuItem,
    #[error("daftar menu berubah")]
    MenuChanged,
    #[error("tidak ada penjualan ganda")]
    NoDuplicates,
    #[error(transparent)]
    Import(#[from] ImportError),
    #[error(transparent)]
    Infrastructure(#[from] StorageError),
}
