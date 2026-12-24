use pandu_domain::area::Profile;
use pandu_domain::watchlist::SavedBy;
use pandu_presentation::watchlist::dto::{BusinessProfileCode, SavedByCode};
use serde_json::json;

#[test]
fn profiles_are_named_the_way_the_owner_types_them() {
    let codes = [Profile::Coffee, Profile::Eatery]
        .map(|profile| serde_json::to_value(BusinessProfileCode::from(profile)).unwrap());

    assert_eq!(codes, [json!("kopi"), json!("makan")]);
}

#[test]
fn the_source_of_a_save_is_owner_or_assistant() {
    let codes = [SavedBy::Owner, SavedBy::Assistant]
        .map(|source| serde_json::to_value(SavedByCode::from(source)).unwrap());

    assert_eq!(codes, [json!("owner"), json!("assistant")]);
}
