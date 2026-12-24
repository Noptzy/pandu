use chrono::NaiveDate;
use thiserror::Error;

pub const MAX_FILE_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_DATA_ROWS: usize = 5_000;

#[derive(Debug, Clone, PartialEq)]
pub enum SheetCell {
    Empty,
    Text(String),
    Number(f64),
    Date(NaiveDate),
}

#[derive(Debug, Clone, PartialEq)]
pub struct SheetRow {
    pub line: u32,
    pub cells: Vec<SheetCell>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SheetError {
    #[error("isi file tidak terbaca sebagai base64")]
    NotBase64,
    #[error("file terlalu besar")]
    TooLarge,
    #[error("jenis file tidak didukung")]
    Unsupported,
    #[error("file rusak atau tidak bisa dibaca")]
    Unreadable,
    #[error("baris terlalu banyak")]
    TooManyRows,
    #[error("pembaca file sedang penuh")]
    Busy,
}

pub trait SheetReader: Send + Sync {
    fn read(
        &self,
        file_name: &str,
        content_base64: &str,
    ) -> impl Future<Output = Result<Vec<SheetRow>, SheetError>> + Send;
}
