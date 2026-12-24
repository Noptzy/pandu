use chrono::NaiveDate;
use pandu_application::sales::import::{Columns, Parsed, RowStatus, classify};
use pandu_domain::sales::SaleFacts;
use pandu_testkit::kitchen_world::{day, kitchen_owner, sample_menu};
use pandu_testkit::text_table;

const COLUMNS: Columns = Columns {
    date: 0,
    product: 1,
    quantity: 2,
    revenue: 3,
};

fn today() -> NaiveDate {
    day("2026-12-18")
}

fn parsed(lines: &[&[&str]]) -> Parsed {
    let menu = [sample_menu(kitchen_owner(1).business_id, 1, "Cappuccino")];
    Parsed::new(&text_table(lines), COLUMNS, &menu, today())
}

#[test]
fn rows_are_split_into_valid_invalid_and_duplicate() {
    let data = parsed(&[
        &["2026-12-17", "cappuccino", "2", "48000"],
        &["2026-12-17", "Cappuccino", "2", "48.000"],
        &["2026-12-16", "CAPPUCCINO", "1", "24000"],
        &["2026-12-17", "Teh", "1", "24000"],
        &["2026-12-17", "", "1", "24000"],
    ]);
    let stored = [SaleFacts {
        menu_item_id: uuid::Uuid::from_u128(1),
        date: day("2026-12-16"),
        quantity: 1,
        revenue: 24_000,
    }];

    let (rows, valid) = classify(data, &stored);

    let statuses: Vec<RowStatus> = rows.iter().map(|row| row.status).collect();
    assert_eq!(
        statuses,
        [
            RowStatus::Valid,
            RowStatus::Duplicate,
            RowStatus::Duplicate,
            RowStatus::Invalid,
            RowStatus::Invalid,
        ]
    );
    assert_eq!(valid.len(), 1);
    assert!(rows[1].reason.as_deref().unwrap().contains("baris 1"));
    assert!(rows[2].reason.as_deref().unwrap().contains("tersimpan"));
    assert!(rows[3].reason.as_deref().unwrap().contains("Teh"));
    assert!(rows[4].reason.as_deref().unwrap().contains("belum diisi"));
}

#[test]
fn an_invalid_row_keeps_what_could_be_read() {
    let (rows, valid) = classify(parsed(&[&["x", "Cappuccino", "2", "-1"]]), &[]);

    assert_eq!((rows[0].date, rows[0].revenue), (None, None));
    assert_eq!(rows[0].quantity, Some(2));
    assert_eq!(rows[0].product_name, "Cappuccino");
    assert_eq!(valid.len(), 0);
}

#[test]
fn a_very_long_unknown_name_does_not_bloat_the_reason() {
    let name = "k".repeat(200);

    let (rows, _) = classify(parsed(&[&["2026-12-17", &name, "1", "1"]]), &[]);

    assert!(rows[0].reason.as_deref().unwrap().len() < 80);
}

#[test]
fn the_date_span_covers_only_rows_that_can_be_stored() {
    let data = parsed(&[
        &["2026-12-10", "Cappuccino", "1", "1"],
        &["2026-12-01", "Teh", "1", "1"],
        &["2026-12-15", "Cappuccino", "1", "1"],
    ]);

    assert_eq!(
        data.date_span(),
        Some((day("2026-12-10"), day("2026-12-15")))
    );
    assert_eq!(parsed(&[]).date_span(), None);
}
