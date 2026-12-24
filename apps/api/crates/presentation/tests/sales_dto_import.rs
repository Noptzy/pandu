use chrono::{TimeZone, Utc};
use pandu_application::sales::import::{ImportPreview, ImportSummary, PreviewRow, RowStatus};
use pandu_presentation::sales::dto::{
    ImportCommitRequest, ImportPreviewRequest, ImportPreviewResponse,
};
use serde_json::{Value, json};

#[test]
fn missing_fields_become_empty_text_so_the_use_case_can_explain_them() {
    let preview: ImportPreviewRequest = serde_json::from_value(json!({})).unwrap();
    let commit: ImportCommitRequest = serde_json::from_value(json!({})).unwrap();

    assert_eq!(
        (preview.file_name, preview.content_base64),
        (String::new(), String::new())
    );
    assert_eq!(commit.token, "");
}

#[test]
fn unreadable_values_of_a_row_are_null_not_zero() {
    let row = PreviewRow {
        line: 3,
        date: None,
        product_name: "Teh".to_owned(),
        quantity: None,
        revenue: None,
        status: RowStatus::Invalid,
        reason: Some("Tanggal belum diisi".to_owned()),
    };
    let preview = ImportPreview {
        token: "t".to_owned(),
        summary: ImportSummary::of(std::slice::from_ref(&row)),
        rows: vec![row],
        expires_at: Utc.with_ymd_and_hms(2026, 12, 18, 9, 15, 0).unwrap(),
    };

    let value: Value = serde_json::to_value(ImportPreviewResponse::from(&preview)).unwrap();

    assert_eq!(value["rows"][0]["date"], Value::Null);
    assert_eq!(value["rows"][0]["quantity"], Value::Null);
    assert_eq!(value["rows"][0]["status"], "invalid");
    assert_eq!(value["rows"][0]["productName"], "Teh");
    assert_eq!(
        value["summary"],
        json!({"total": 1, "valid": 0, "invalid": 1, "duplicate": 0})
    );
    assert_eq!(value["expiresAt"], "2026-12-18T09:15:00Z");
}
