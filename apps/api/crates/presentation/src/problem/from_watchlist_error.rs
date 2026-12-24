use pandu_application::watchlist::{InvalidItem, WatchlistError};
use pandu_domain::watchlist::WATCHLIST_NOTE_MAX_LENGTH;

use super::api_error::ApiError;
use super::details::FieldIssue;
use super::from_auth_error::storage_failure;

pub const WATCHLIST_NOT_FOUND: &str =
    "Incaran tidak ditemukan. Muat ulang daftar incaran lalu coba lagi.";

fn issue_for(item: InvalidItem) -> FieldIssue {
    match item {
        InvalidItem::UnknownProfile => FieldIssue::new(
            "body.profile",
            "UNKNOWN_PROFILE",
            "Jenis usaha tidak dikenal. Pilih kopi atau makan.",
        ),
        InvalidItem::UnknownArea => FieldIssue::new(
            "body.areaId",
            "AREA_UNKNOWN",
            "Kecamatan tidak ditemukan. Pilih kecamatan dari daftar.",
        ),
        InvalidItem::NoteTooLong => FieldIssue::new(
            "body.note",
            "NOTE_TOO_LONG",
            format!("Catatan maksimal {WATCHLIST_NOTE_MAX_LENGTH} karakter."),
        ),
        InvalidItem::NoteControlCharacter => FieldIssue::new(
            "body.note",
            "NOTE_INVALID",
            "Catatan hanya boleh satu baris berisi huruf dan tanda baca biasa.",
        ),
    }
}

impl From<WatchlistError> for ApiError {
    fn from(error: WatchlistError) -> Self {
        match error {
            WatchlistError::InvalidInput(items) => {
                Self::Invalid(items.into_iter().map(issue_for).collect())
            }
            WatchlistError::NotFound => Self::Missing(WATCHLIST_NOT_FOUND),
            WatchlistError::AlreadySaved => Self::Conflict(FieldIssue::new(
                "body.areaId",
                "ALREADY_SAVED",
                "Area ini sudah ada di daftar incaran untuk jenis usaha itu.",
            )),
            WatchlistError::Infrastructure(storage) => storage_failure(storage),
        }
    }
}
