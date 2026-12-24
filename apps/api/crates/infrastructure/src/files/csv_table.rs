use csv::ReaderBuilder;
use pandu_domain::ports::{SheetCell, SheetError, SheetRow};

use super::cells::{MAX_COLUMNS, text_cell, within_row_limit};

const DELIMITERS: [u8; 3] = *b",;\t";
const BYTE_ORDER_MARK: char = '\u{feff}';

fn delimiter_of(text: &str) -> u8 {
    let header = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();
    let occurrences = |mark: u8| header.bytes().filter(|byte| *byte == mark).count();
    DELIMITERS
        .into_iter()
        .rev()
        .max_by_key(|mark| occurrences(*mark))
        .unwrap_or(b',')
}

pub fn read(bytes: &[u8]) -> Result<Vec<SheetRow>, SheetError> {
    if bytes.contains(&0) {
        return Err(SheetError::Unsupported);
    }
    let decoded = String::from_utf8_lossy(bytes);
    let text = decoded.trim_start_matches(BYTE_ORDER_MARK);
    let mut reader = ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter_of(text))
        .from_reader(text.as_bytes());
    let mut rows = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|_| SheetError::Unreadable)?;
        let line = record.position().map_or(0, csv::Position::line);
        let cells: Vec<SheetCell> = record.iter().take(MAX_COLUMNS).map(text_cell).collect();
        if cells.iter().all(|cell| *cell == SheetCell::Empty) {
            continue;
        }
        rows.push(SheetRow {
            line: u32::try_from(line).unwrap_or(u32::MAX),
            cells,
        });
        within_row_limit(rows.len())?;
    }
    Ok(rows)
}
