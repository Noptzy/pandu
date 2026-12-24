use chrono::{TimeZone, Utc};
use pandu_domain::StorageError;
use pandu_domain::session::Session;
use pandu_infrastructure::auth::session_codec::{decode, encode};
use uuid::Uuid;

fn session() -> Session {
    let issued = Utc.with_ymd_and_hms(2026, 12, 18, 9, 0, 0).unwrap();
    Session {
        user_id: Uuid::new_v4(),
        business_id: Uuid::new_v4(),
        issued_at: issued,
        last_active_at: issued + chrono::TimeDelta::minutes(7),
    }
}

#[test]
fn a_session_survives_a_round_trip_exactly() {
    let original = session();

    let restored = decode(&encode(&original).unwrap()).unwrap();

    assert_eq!(restored, original);
}

#[test]
fn the_payload_names_the_four_fields_and_nothing_secret() {
    let payload = encode(&session()).unwrap();

    for field in ["user_id", "business_id", "issued_at", "last_active_at"] {
        assert!(payload.contains(field), "{field}");
    }
    assert!(!payload.contains("token"));
}

#[test]
fn unreadable_payloads_are_corrupt_without_echoing_them() {
    for payload in [
        "",
        "bukan json",
        "{}",
        "null",
        r#"{"user_id":"x"}"#,
        &encode(&session()).unwrap().replace("user_id", "pengguna"),
        &encode(&session()).unwrap().replace('}', r#","extra":1}"#),
    ] {
        let error = decode(payload).unwrap_err();

        let StorageError::Corrupt(reason) = error else {
            panic!("expected corrupt");
        };
        assert!(!reason.contains("bukan json"));
    }
}
