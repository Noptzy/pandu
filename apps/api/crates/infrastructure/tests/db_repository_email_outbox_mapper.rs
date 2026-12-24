use chrono::Utc;
use pandu_domain::StorageError;
use pandu_domain::ports::EmailRequest;
use pandu_domain::user::Email;
use pandu_infrastructure::db::repository::email_outbox_mapper::{decode_request, new_row};
use serde_json::json;
use uuid::Uuid;

#[test]
fn every_request_survives_the_round_trip() {
    let requests = [
        EmailRequest::ResetLink {
            email: Email::parse("rani@kopisenja.id").unwrap(),
        },
        EmailRequest::PasswordChanged {
            user_id: Uuid::from_u128(7),
        },
    ];

    for request in requests {
        let row = new_row(Uuid::from_u128(1), &request, Utc::now());

        assert_eq!(decode_request(row.payload.unwrap()), Ok(request));
    }
}

#[test]
fn a_damaged_payload_is_corrupt_and_never_echoed() {
    for payload in [
        json!(null),
        json!({}),
        json!({ "kind": "rahasia" }),
        json!({ "kind": "resetLink" }),
        json!({ "kind": "resetLink", "email": "rahasia" }),
        json!({ "kind": "passwordChanged", "userId": "rahasia" }),
    ] {
        let outcome = decode_request(payload.clone());

        assert!(
            matches!(outcome, Err(StorageError::Corrupt(ref reason)) if !reason.contains("rahasia")),
            "{payload}"
        );
    }
}
