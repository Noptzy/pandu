use pandu_domain::ports::{MAX_DATA_ROWS, SheetCell, SheetError};

pub const MAX_COLUMNS: usize = 64;
pub const MAX_CELL_CHARS: usize = 200;
pub const MAX_SCANNED_CHARS: usize = MAX_CELL_CHARS * 2;
pub const MAX_TABLE_ROWS: usize = MAX_DATA_ROWS + 1;

#[must_use]
pub fn text_cell(raw: &str) -> SheetCell {
    let head: String = raw.chars().take(MAX_SCANNED_CHARS).collect();
    let trimmed = head.trim();
    if trimmed.is_empty() {
        return SheetCell::Empty;
    }
    SheetCell::Text(trimmed.chars().take(MAX_CELL_CHARS).collect())
}

pub fn within_row_limit(rows: usize) -> Result<(), SheetError> {
    if rows > MAX_TABLE_ROWS {
        Err(SheetError::TooManyRows)
    } else {
        Ok(())
    }
}
