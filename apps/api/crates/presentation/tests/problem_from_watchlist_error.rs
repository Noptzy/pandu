use pandu_application::watchlist::{InvalidItem, WatchlistError};
use pandu_domain::StorageError;
use pandu_presentation::problem::{ApiError, WATCHLIST_NOT_FOUND};

#[test]
fn every_wrong_item_names_its_field_and_code() {
    let items = vec![
        InvalidItem::UnknownProfile,
        InvalidItem::UnknownArea,
        InvalidItem::NoteTooLong,
        InvalidItem::NoteControlCharacter,
    ];

    let ApiError::Invalid(found) = ApiError::from(WatchlistError::InvalidInput(items)) else {
        panic!("expected a validation error");
    };

    let named: Vec<(&str, &str)> = found
        .iter()
        .map(|issue| (issue.location.as_str(), issue.code.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("body.profile", "UNKNOWN_PROFILE"),
            ("body.areaId", "AREA_UNKNOWN"),
            ("body.note", "NOTE_TOO_LONG"),
            ("body.note", "NOTE_INVALID"),
        ]
    );
}

#[test]
fn a_duplicate_is_a_conflict_on_the_area() {
    let ApiError::Conflict(issue) = ApiError::from(WatchlistError::AlreadySaved) else {
        panic!("expected a conflict");
    };

    assert_eq!(issue.location, "body.areaId");
    assert_eq!(issue.code, "ALREADY_SAVED");
}

#[test]
fn a_missing_item_is_404_and_storage_problems_keep_their_status() {
    assert_eq!(
        ApiError::from(WatchlistError::NotFound),
        ApiError::Missing(WATCHLIST_NOT_FOUND)
    );
    assert_eq!(
        ApiError::from(WatchlistError::Infrastructure(StorageError::Unavailable)),
        ApiError::Unavailable
    );
}
