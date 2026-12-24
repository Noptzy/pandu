use pandu_domain::ports::{SheetCell, SheetError};
use pandu_infrastructure::files::cells::{
    MAX_CELL_CHARS, MAX_SCANNED_CHARS, MAX_TABLE_ROWS, text_cell, within_row_limit,
};

#[test]
fn text_is_trimmed_blank_text_is_empty_and_long_text_is_cut() {
    assert_eq!(text_cell("  Kopi  "), SheetCell::Text("Kopi".to_owned()));
    assert_eq!(text_cell(" \t "), SheetCell::Empty);
    assert_eq!(
        text_cell(&"é".repeat(MAX_CELL_CHARS + 50)),
        SheetCell::Text("é".repeat(MAX_CELL_CHARS))
    );
}

#[test]
fn only_the_start_of_a_huge_value_is_ever_looked_at() {
    let padded = " ".repeat(MAX_SCANNED_CHARS) + "Kopi";

    assert_eq!(text_cell(&padded), SheetCell::Empty);
}

#[test]
fn the_header_plus_five_thousand_rows_is_the_last_accepted_size() {
    assert_eq!(MAX_TABLE_ROWS, 5_001);
    assert_eq!(within_row_limit(MAX_TABLE_ROWS), Ok(()));
    assert_eq!(
        within_row_limit(MAX_TABLE_ROWS + 1),
        Err(SheetError::TooManyRows)
    );
}
