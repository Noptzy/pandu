use pandu_application::sales::import::{ImportSummary, PreviewRow, RowStatus};

fn row(status: RowStatus) -> PreviewRow {
    PreviewRow {
        line: 2,
        date: None,
        product_name: String::new(),
        quantity: None,
        revenue: None,
        status,
        reason: None,
    }
}

#[test]
fn each_status_is_counted_and_has_its_own_code() {
    let rows = [
        row(RowStatus::Valid),
        row(RowStatus::Invalid),
        row(RowStatus::Invalid),
        row(RowStatus::Duplicate),
    ];

    let summary = ImportSummary::of(&rows);

    assert_eq!(
        summary,
        ImportSummary {
            total: 4,
            valid: 1,
            invalid: 2,
            duplicate: 1,
        }
    );
    assert_eq!(
        [RowStatus::Valid, RowStatus::Invalid, RowStatus::Duplicate].map(RowStatus::as_str),
        ["valid", "invalid", "duplicate"]
    );
    assert_eq!(ImportSummary::of(&[]), ImportSummary::default());
}
