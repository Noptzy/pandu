use std::io::{self, Cursor, Read};

use pandu_domain::ports::SheetError;
use zip::ZipArchive;

pub const MAX_UNPACKED_BYTES: u64 = 20 * 1024 * 1024;
pub const MAX_ENTRIES: usize = 200;

pub fn check(bytes: &[u8]) -> Result<(), SheetError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|_| SheetError::Unreadable)?;
    if archive.len() > MAX_ENTRIES {
        return Err(SheetError::TooLarge);
    }
    let mut left = MAX_UNPACKED_BYTES;
    for index in 0..archive.len() {
        let entry = archive
            .by_index(index)
            .map_err(|_| SheetError::Unreadable)?;
        let unpacked = io::copy(&mut entry.take(left + 1), &mut io::sink())
            .map_err(|_| SheetError::Unreadable)?;
        left = left.checked_sub(unpacked).ok_or(SheetError::TooLarge)?;
    }
    Ok(())
}
