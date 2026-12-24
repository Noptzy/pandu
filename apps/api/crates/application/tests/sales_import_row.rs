use chrono::NaiveDate;
use pandu_application::sales::import::row::{date_of, quantity_of, revenue_of, text_of};
use pandu_domain::ports::{SheetCell, SheetRow};

fn text(value: &str) -> SheetCell {
    SheetCell::Text(value.to_owned())
}

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 18).unwrap()
}

#[test]
fn a_spreadsheet_date_and_a_written_date_are_both_accepted() {
    let written = date_of(&text("17/12/2026"), today());
    let native = date_of(
        &SheetCell::Date(NaiveDate::from_ymd_opt(2026, 12, 17).unwrap()),
        today(),
    );

    assert_eq!(written, native);
    assert!(written.is_ok());
}

#[test]
fn every_bad_date_says_what_is_wrong() {
    for (cell, expected) in [
        (SheetCell::Empty, "Tanggal belum diisi"),
        (text("besok"), "tidak dikenal"),
        (SheetCell::Number(46_000.0), "tidak dikenal"),
        (text("2026-12-19"), "masa depan"),
        (text("1999-01-01"), "terlalu lama"),
    ] {
        let reason = date_of(&cell, today()).unwrap_err();
        assert!(reason.contains(expected), "{reason}");
    }
}

#[test]
fn numbers_may_be_numeric_cells_or_written_amounts() {
    assert_eq!(quantity_of(&SheetCell::Number(12.0)), Ok(12));
    assert_eq!(quantity_of(&text("1.200")), Ok(1_200));
    assert_eq!(revenue_of(&text("Rp 288.000")), Ok(288_000));
    assert_eq!(revenue_of(&SheetCell::Number(0.0)), Ok(0));
}

#[test]
fn bad_numbers_name_the_column_and_never_round() {
    for (cell, expected) in [
        (SheetCell::Empty, "Jumlah belum diisi"),
        (SheetCell::Number(2.5), "harus angka bulat"),
        (SheetCell::Number(-2.0), "tidak boleh negatif"),
        (SheetCell::Number(0.0), "1 sampai 1.000.000"),
        (SheetCell::Number(1e30), "harus angka bulat"),
        (text("dua"), "\"dua\""),
    ] {
        let reason = quantity_of(&cell).unwrap_err();
        assert!(reason.contains(expected), "{reason}");
    }
    assert!(revenue_of(&SheetCell::Number(-1.0)).is_err());
    assert!(revenue_of(&SheetCell::Number(1e13)).is_err());
}

#[test]
fn a_reason_quotes_only_the_start_of_a_huge_value() {
    let reason = quantity_of(&text(&"x".repeat(200))).unwrap_err();

    assert!(reason.len() < 80, "{reason}");
}

#[test]
fn cells_past_the_end_of_a_short_row_are_empty() {
    let row = SheetRow {
        line: 2,
        cells: vec![text(" Kopi ")],
    };

    assert_eq!(
        text_of(pandu_application::sales::import::row::cell(&row, 0)),
        "Kopi"
    );
    assert_eq!(
        text_of(pandu_application::sales::import::row::cell(&row, 9)),
        ""
    );
}
