use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::session::Session;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const UNREADABLE_SESSION: &str = "sesi tersimpan tidak terbaca";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredSession {
    user_id: Uuid,
    business_id: Uuid,
    issued_at: DateTime<Utc>,
    last_active_at: DateTime<Utc>,
}

pub fn encode(session: &Session) -> Result<String, StorageError> {
    serde_json::to_string(&StoredSession {
        user_id: session.user_id,
        business_id: session.business_id,
        issued_at: session.issued_at,
        last_active_at: session.last_active_at,
    })
    .map_err(|_| StorageError::Corrupt(UNREADABLE_SESSION.to_owned()))
}

pub fn decode(payload: &str) -> Result<Session, StorageError> {
    let stored: StoredSession = serde_json::from_str(payload)
        .map_err(|_| StorageError::Corrupt(UNREADABLE_SESSION.to_owned()))?;
    Ok(Session {
        user_id: stored.user_id,
        business_id: stored.business_id,
        issued_at: stored.issued_at,
        last_active_at: stored.last_active_at,
    })
}
