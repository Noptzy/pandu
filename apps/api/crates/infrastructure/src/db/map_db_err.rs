use pandu_domain::StorageError;
use sea_orm::DbErr;

const UNREADABLE_ROW: &str = "baris tidak sesuai skema";

pub fn map_db_err(error: &DbErr) -> StorageError {
    tracing::error!(error = %error, "database operation failed");
    match error {
        DbErr::Type(_) | DbErr::Json(_) | DbErr::TryIntoErr { .. } => {
            StorageError::Corrupt(UNREADABLE_ROW.to_owned())
        }
        _ => StorageError::Unavailable,
    }
}
