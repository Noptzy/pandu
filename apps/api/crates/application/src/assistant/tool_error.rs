use pandu_domain::StorageError;
use thiserror::Error;

use crate::area::AreaError;
use crate::production::ProductionError;
use crate::sales::SalesError;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ToolError {
    #[error("Alat yang diminta tidak ada.")]
    UnknownTool,
    #[error("Butuh akun untuk melakukan ini.")]
    NotAllowed,
    #[error("{0}")]
    InvalidArguments(String),
    #[error("Data sedang tidak bisa dijangkau. Coba lagi sebentar lagi.")]
    Unavailable,
}

impl ToolError {
    #[must_use]
    pub fn invalid(reason: impl Into<String>) -> Self {
        Self::InvalidArguments(reason.into())
    }
}

impl From<StorageError> for ToolError {
    fn from(_: StorageError) -> Self {
        Self::Unavailable
    }
}

impl From<AreaError> for ToolError {
    fn from(error: AreaError) -> Self {
        match error {
            AreaError::Infrastructure(storage) => storage.into(),
            AreaError::NotFound(_) => Self::invalid("Kecamatan itu tidak ada di Kota Bandung."),
            AreaError::InvalidInput(_) => Self::invalid("Pilihan kecamatan tidak bisa dipakai."),
        }
    }
}

impl From<ProductionError> for ToolError {
    fn from(error: ProductionError) -> Self {
        match error {
            ProductionError::Infrastructure(storage) => storage.into(),
            _ => Self::invalid("Rencana produksi belum bisa dihitung."),
        }
    }
}

impl From<SalesError> for ToolError {
    fn from(error: SalesError) -> Self {
        match error {
            SalesError::Infrastructure(storage) => storage.into(),
            _ => Self::invalid("Catatan penjualan belum bisa dibaca."),
        }
    }
}
