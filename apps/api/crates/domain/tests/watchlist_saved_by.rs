use std::str::FromStr;

use pandu_domain::watchlist::{SavedBy, UnknownSavedBy};

#[test]
fn every_value_round_trips_through_its_text() {
    for saved_by in SavedBy::ALL {
        assert_eq!(SavedBy::from_str(saved_by.as_str()), Ok(saved_by));
    }
}

#[test]
fn the_stored_words_are_owner_and_assistant() {
    assert_eq!(SavedBy::Owner.as_str(), "owner");
    assert_eq!(SavedBy::Assistant.as_str(), "assistant");
}

#[test]
fn other_words_are_refused() {
    for raw in ["", "Owner", "system", " assistant"] {
        assert_eq!(
            SavedBy::from_str(raw),
            Err(UnknownSavedBy(raw.to_owned())),
            "{raw:?}"
        );
    }
}
