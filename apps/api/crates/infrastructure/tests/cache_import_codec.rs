use chrono::{NaiveDate, TimeZone, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::PendingImport;
use pandu_domain::sales::SaleFacts;
use pandu_infrastructure::cache::import_codec::{decode, encode};
use uuid::Uuid;

#[test]
fn a_pending_import_reads_back_exactly() {
    let pending = PendingImport {
        rows: vec![SaleFacts {
            menu_item_id: Uuid::from_u128(7),
            date: NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
            quantity: u32::MAX,
            revenue: i64::MAX,
        }],
        expires_at: Utc.with_ymd_and_hms(2026, 12, 18, 9, 15, 0).unwrap(),
    };

    let read = decode(&encode(&pending).unwrap()).unwrap();

    assert_eq!(read, pending);
}

#[test]
fn damaged_payloads_are_corrupt_not_an_empty_import() {
    for payload in ["", "{}", "[]", r#"{"expires_at":"x","rows":[]}"#] {
        assert!(
            matches!(decode(payload), Err(StorageError::Corrupt(_))),
            "{payload}"
        );
    }
}
