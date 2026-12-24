use pandu_application::watchlist::{parse_profile_code, profile_code, profile_label};
use pandu_domain::area::Profile;

#[test]
fn each_profile_round_trips_through_its_short_word() {
    for profile in Profile::ALL {
        assert_eq!(parse_profile_code(profile_code(profile)), Some(profile));
    }
}

#[test]
fn the_words_are_kopi_and_makan() {
    assert_eq!(profile_code(Profile::Coffee), "kopi");
    assert_eq!(profile_code(Profile::Eatery), "makan");
    assert_eq!(profile_label(Profile::Coffee), "Kedai kopi");
    assert_eq!(profile_label(Profile::Eatery), "Warung makan");
}

#[test]
fn area_query_words_and_blanks_are_not_accepted() {
    for raw in ["coffee", "eatery", "", "KOPI", "kopi "] {
        assert_eq!(parse_profile_code(raw), None, "{raw:?}");
    }
}
