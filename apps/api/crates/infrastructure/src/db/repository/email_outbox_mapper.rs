use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::EmailRequest;
use pandu_domain::user::Email;
use sea_orm::ActiveValue::Set;
use sea_orm::prelude::Json;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::db::entities::email_outbox;

const UNREADABLE_REQUEST: &str = "permintaan email tersimpan tidak terbaca";

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Payload {
    ResetLink { email: String },
    PasswordChanged { user_id: Uuid },
}

fn unreadable<E>(_: E) -> StorageError {
    StorageError::Corrupt(UNREADABLE_REQUEST.to_owned())
}

#[must_use]
pub fn new_row(id: Uuid, request: &EmailRequest, now: DateTime<Utc>) -> email_outbox::ActiveModel {
    let payload = match request {
        EmailRequest::ResetLink { email } => {
            json!({ "kind": "resetLink", "email": email.as_str() })
        }
        EmailRequest::PasswordChanged { user_id } => {
            json!({ "kind": "passwordChanged", "userId": user_id })
        }
    };
    email_outbox::ActiveModel {
        id: Set(id),
        payload: Set(payload),
        attempts: Set(0),
        available_at: Set(now.fixed_offset()),
        created_at: Set(now.fixed_offset()),
    }
}

pub fn decode_request(payload: Json) -> Result<EmailRequest, StorageError> {
    match serde_json::from_value(payload).map_err(unreadable)? {
        Payload::ResetLink { email } => Ok(EmailRequest::ResetLink {
            email: Email::parse(&email).map_err(unreadable)?,
        }),
        Payload::PasswordChanged { user_id } => Ok(EmailRequest::PasswordChanged { user_id }),
    }
}
