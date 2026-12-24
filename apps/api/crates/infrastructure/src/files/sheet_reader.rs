use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use pandu_domain::ports::{MAX_FILE_BYTES, SheetError, SheetReader, SheetRow};
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use super::{csv_table, xlsx_table, zip_guard};

pub const PARSE_SLOTS: usize = 2;
pub const MAX_ENCODED_CHARS: usize = MAX_FILE_BYTES.div_ceil(3) * 4;
const SLOT_WAIT: Duration = Duration::from_secs(2);
const ZIP_MAGIC: &[u8] = b"PK\x03\x04";
const TEXT_EXTENSIONS: [&str; 2] = [".csv", ".txt"];
const WORKBOOK_EXTENSION: &str = ".xlsx";

#[derive(Clone)]
pub struct SpreadsheetReader {
    slots: Arc<Semaphore>,
}

impl SpreadsheetReader {
    #[must_use]
    pub fn new() -> Self {
        Self::with_slots(PARSE_SLOTS)
    }

    #[must_use]
    pub fn with_slots(slots: usize) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(slots)),
        }
    }
}

impl Default for SpreadsheetReader {
    fn default() -> Self {
        Self::new()
    }
}

fn parse(file_name: &str, encoded: &str) -> Result<Vec<SheetRow>, SheetError> {
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| SheetError::NotBase64)?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(SheetError::TooLarge);
    }
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes.starts_with(ZIP_MAGIC) {
        zip_guard::check(&bytes)?;
        return xlsx_table::read(bytes);
    }
    let lowered = file_name.trim().to_lowercase();
    if TEXT_EXTENSIONS
        .iter()
        .any(|extension| lowered.ends_with(extension))
    {
        csv_table::read(&bytes)
    } else if lowered.ends_with(WORKBOOK_EXTENSION) {
        Err(SheetError::Unreadable)
    } else {
        Err(SheetError::Unsupported)
    }
}

impl SheetReader for SpreadsheetReader {
    async fn read(
        &self,
        file_name: &str,
        content_base64: &str,
    ) -> Result<Vec<SheetRow>, SheetError> {
        if content_base64.len() > MAX_ENCODED_CHARS {
            return Err(SheetError::TooLarge);
        }
        let permit = timeout(SLOT_WAIT, Arc::clone(&self.slots).acquire_owned())
            .await
            .map_err(|_| SheetError::Busy)?
            .map_err(|_| SheetError::Busy)?;
        let file_name = file_name.to_owned();
        let encoded = content_base64.to_owned();
        spawn_blocking(move || {
            let _permit = permit;
            parse(&file_name, &encoded)
        })
        .await
        .map_err(|_| SheetError::Unreadable)?
    }
}
