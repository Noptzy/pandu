use chrono::{DateTime, NaiveDate, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::PendingImport;
use pandu_domain::sales::SaleFacts;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

const UNREADABLE_PREVIEW: &str = "pratinjau impor tersimpan tidak terbaca";

#[derive(Serialize, Deserialize)]
struct StoredImport {
    expires_at: DateTime<Utc>,
    rows: Vec<(Uuid, NaiveDate, u32, i64)>,
}

fn corrupt(_: serde_json::Error) -> StorageError {
    StorageError::Corrupt(UNREADABLE_PREVIEW.to_owned())
}

pub fn encode(pending: &PendingImport) -> Result<String, StorageError> {
    serde_json::to_string(&StoredImport {
        expires_at: pending.expires_at,
        rows: pending
            .rows
            .iter()
            .map(|row| (row.menu_item_id, row.date, row.quantity, row.revenue))
            .collect(),
    })
    .map_err(corrupt)
}

pub fn decode(payload: &str) -> Result<PendingImport, StorageError> {
    let stored: StoredImport = serde_json::from_str(payload).map_err(corrupt)?;
    Ok(PendingImport {
        expires_at: stored.expires_at,
        rows: stored
            .rows
            .into_iter()
            .map(|(menu_item_id, date, quantity, revenue)| SaleFacts {
                menu_item_id,
                date,
                quantity,
                revenue,
            })
            .collect(),
    })
}
