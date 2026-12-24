use std::collections::BTreeMap;
use std::io::Cursor;

use calamine::{DataRef, Reader, Xlsx};
use pandu_domain::ports::{SheetCell, SheetError, SheetRow};

use super::cells::{MAX_COLUMNS, text_cell, within_row_limit};

const WHOLE_TOLERANCE: f64 = 1e-6;

fn number(value: f64) -> SheetCell {
    if (value - value.round()).abs() < WHOLE_TOLERANCE {
        SheetCell::Number(value.round())
    } else {
        SheetCell::Number(value)
    }
}

fn convert(value: &DataRef<'_>) -> SheetCell {
    match value {
        DataRef::String(text) | DataRef::DateTimeIso(text) | DataRef::DurationIso(text) => {
            text_cell(text)
        }
        DataRef::SharedString(text) => text_cell(text),
        DataRef::Int(whole) => text_cell(&whole.to_string()),
        DataRef::Float(float) => number(*float),
        DataRef::Bool(flag) => text_cell(&flag.to_string()),
        DataRef::DateTime(moment) if moment.is_datetime() => moment
            .as_datetime()
            .map_or(SheetCell::Empty, |found| SheetCell::Date(found.date())),
        DataRef::DateTime(moment) => number(moment.as_f64()),
        DataRef::Error(_) => text_cell("#ERROR"),
        DataRef::Empty => SheetCell::Empty,
    }
}

pub fn read(bytes: Vec<u8>) -> Result<Vec<SheetRow>, SheetError> {
    let unreadable = |_| SheetError::Unreadable;
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(unreadable)?;
    let name = book
        .sheet_names()
        .first()
        .cloned()
        .ok_or(SheetError::Unreadable)?;
    let mut reader = book.worksheet_cells_reader(&name).map_err(unreadable)?;
    let mut rows: BTreeMap<u32, Vec<SheetCell>> = BTreeMap::new();
    while let Some(cell) = reader.next_cell().map_err(unreadable)? {
        let (row, column) = cell.get_position();
        let column = usize::try_from(column).unwrap_or(usize::MAX);
        let value = convert(cell.get_value());
        if column >= MAX_COLUMNS || value == SheetCell::Empty {
            continue;
        }
        let cells = rows.entry(row).or_default();
        if cells.len() <= column {
            cells.resize(column + 1, SheetCell::Empty);
        }
        cells[column] = value;
        within_row_limit(rows.len())?;
    }
    Ok(rows
        .into_iter()
        .map(|(row, cells)| SheetRow {
            line: row.saturating_add(1),
            cells,
        })
        .collect())
}
