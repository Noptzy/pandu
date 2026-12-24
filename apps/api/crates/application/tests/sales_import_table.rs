use pandu_application::sales::import::Columns;
use pandu_domain::ports::{SheetCell, SheetRow};
use pandu_testkit::text_table;

fn header(names: &[&str]) -> SheetRow {
    text_table(&[names]).remove(0)
}

#[test]
fn columns_are_found_in_any_order_and_letter_case() {
    let found = Columns::locate(&header(&[
        "Catatan",
        " PENDAPATAN ",
        "Jumlah",
        "Menu",
        "Tanggal",
    ]));

    assert_eq!(
        found,
        Ok(Columns {
            date: 4,
            product: 3,
            quantity: 2,
            revenue: 1,
        })
    );
}

#[test]
fn every_missing_column_is_listed_once() {
    assert_eq!(
        Columns::locate(&header(&["produk", "total"])),
        Err(vec!["tanggal", "jumlah", "pendapatan"])
    );
}

#[test]
fn numbers_in_the_header_are_not_column_names() {
    let row = SheetRow {
        line: 1,
        cells: vec![SheetCell::Number(1.0), SheetCell::Empty],
    };

    assert_eq!(Columns::locate(&row).unwrap_err().len(), 4);
}
