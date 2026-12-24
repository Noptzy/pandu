use pandu_application::watchlist::{InvalidItem, WatchlistError};
use pandu_domain::StorageError;

#[test]
fn a_storage_error_becomes_an_infrastructure_error() {
    let error = WatchlistError::from(StorageError::Unavailable);

    assert_eq!(
        error,
        WatchlistError::Infrastructure(StorageError::Unavailable)
    );
}

#[test]
fn an_invalid_input_error_counts_its_fields() {
    let error =
        WatchlistError::InvalidInput(vec![InvalidItem::UnknownArea, InvalidItem::UnknownProfile]);

    assert_eq!(error.to_string(), "2 isian tidak valid");
}
