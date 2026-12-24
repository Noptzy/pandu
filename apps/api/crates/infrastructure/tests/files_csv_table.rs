use pandu_domain::ports::{SheetCell, SheetError, SheetRow};
use pandu_infrastructure::files::csv_table::read;

fn words(row: &SheetRow) -> Vec<String> {
    row.cells
        .iter()
        .map(|cell| match cell {
            SheetCell::Text(text) => text.clone(),
            _ => String::new(),
        })
        .collect()
}

#[test]
fn commas_semicolons_and_tabs_are_recognised_from_the_header() {
    for separator in [",", ";", "\t"] {
        let file =
            ["tanggal", "produk"].join(separator) + "\n" + &["2026-12-17", "Kopi"].join(separator);

        let rows = read(file.as_bytes()).unwrap();

        assert_eq!(words(&rows[1]), ["2026-12-17", "Kopi"], "{separator:?}");
    }
}

#[test]
fn a_byte_order_mark_quotes_and_windows_line_ends_are_handled() {
    let file = "\u{feff}produk;jumlah\r\n\"Kopi; Susu\";\"1.200\"\r\n";

    let rows = read(file.as_bytes()).unwrap();

    assert_eq!(words(&rows[0]), ["produk", "jumlah"]);
    assert_eq!(words(&rows[1]), ["Kopi; Susu", "1.200"]);
}

#[test]
fn blank_lines_are_skipped_but_line_numbers_stay_those_of_the_file() {
    let rows = read(b"a,b\n\n,\n1,2\n").unwrap();

    let lines: Vec<u32> = rows.iter().map(|row| row.line).collect();
    assert_eq!(lines, [1, 4]);
}

#[test]
fn binary_content_is_refused_and_bad_utf8_does_not_fail_the_file() {
    assert_eq!(read(b"a,b\n\0,1"), Err(SheetError::Unsupported));
    let rows = read(b"a,b\n\xff,1").unwrap();
    assert_eq!(rows.len(), 2);
}

#[test]
fn extra_columns_are_dropped_and_too_many_rows_stop_reading() {
    let wide = vec!["x"; 500].join(",");
    assert_eq!(read(wide.as_bytes()).unwrap()[0].cells.len(), 64);

    let long = "a,b\n".repeat(5_002);
    assert_eq!(read(long.as_bytes()), Err(SheetError::TooManyRows));
    assert_eq!(read("a,b\n".repeat(5_001).as_bytes()).unwrap().len(), 5_001);
}
