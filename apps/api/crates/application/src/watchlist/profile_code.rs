use pandu_domain::area::Profile;

#[must_use]
pub const fn profile_code(profile: Profile) -> &'static str {
    match profile {
        Profile::Coffee => "kopi",
        Profile::Eatery => "makan",
    }
}

#[must_use]
pub fn parse_profile_code(code: &str) -> Option<Profile> {
    Profile::ALL
        .into_iter()
        .find(|profile| profile_code(*profile) == code)
}

#[must_use]
pub const fn profile_label(profile: Profile) -> &'static str {
    match profile {
        Profile::Coffee => "Kedai kopi",
        Profile::Eatery => "Warung makan",
    }
}
