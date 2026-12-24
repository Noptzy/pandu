use pandu_domain::area::{Profile, UnknownProfile};

#[test]
fn known_profiles_parse_from_their_names() {
    assert_eq!("coffee".parse::<Profile>(), Ok(Profile::Coffee));
    assert_eq!("eatery".parse::<Profile>(), Ok(Profile::Eatery));
}

#[test]
fn names_round_trip_for_every_profile() {
    for profile in Profile::ALL {
        assert_eq!(profile.as_str().parse::<Profile>(), Ok(profile));
    }
}

#[test]
fn unknown_names_are_rejected_with_the_given_text() {
    for name in [
        "", "Coffee", " coffee", "coffee ", "bakery", "kopi", "eatery\n",
    ] {
        assert_eq!(
            name.parse::<Profile>(),
            Err(UnknownProfile(name.to_owned()))
        );
    }
}

#[test]
fn error_message_quotes_the_unknown_name() {
    let error = "bakery".parse::<Profile>().expect_err("unknown");
    assert_eq!(error.to_string(), "profil \"bakery\" tidak dikenal");
}
