#[path = "common/archive.rs"]
mod archive;
#[path = "common/workbook.rs"]
mod workbook;

use archive::archive;
use chrono::NaiveDate;
use pandu_domain::ports::{SheetCell, SheetError};
use pandu_infrastructure::files::xlsx_table::read;
use workbook::{text, workbook};

#[test]
fn text_numbers_and_dates_keep_their_kind_and_row_number() {
    let sheet = format!(
        r#"<row r="1">{}</row><row r="3"><c r="A3" s="1"><v>46373</v></c>{}<c r="C3"><v>3</v></c><c r="D3"><v>2.5</v></c></row>"#,
        text("A1", "tanggal"),
        text("B3", " Kopi "),
    );

    let rows = read(workbook(&sheet)).unwrap();

    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].line, rows[1].line), (1, 3));
    assert_eq!(
        rows[1].cells,
        [
            SheetCell::Date(NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()),
            SheetCell::Text("Kopi".to_owned()),
            SheetCell::Number(3.0),
            SheetCell::Number(2.5),
        ]
    );
}

#[test]
fn far_away_columns_and_empty_rows_do_not_cost_memory() {
    let sheet = format!(
        r#"<row r="1">{}{}</row><row r="1000000"><c r="XFD1000000"><v>1</v></c></row>"#,
        text("A1", "tanggal"),
        text("XFD1", "jauh"),
    );

    let rows = read(workbook(&sheet)).unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].cells.len(), 1);
}

#[test]
fn more_rows_than_the_limit_stop_reading() {
    let sheet = (1..=5_002)
        .map(|row| format!(r#"<row r="{row}"><c r="A{row}"><v>1</v></c></row>"#))
        .collect::<Vec<_>>()
        .concat();

    assert_eq!(read(workbook(&sheet)), Err(SheetError::TooManyRows));
}

#[test]
fn an_archive_that_is_not_a_workbook_is_unreadable() {
    assert_eq!(
        read(archive(&[("a.txt", b"halo")])),
        Err(SheetError::Unreadable)
    );
    assert_eq!(read(b"bukan zip".to_vec()), Err(SheetError::Unreadable));
}
