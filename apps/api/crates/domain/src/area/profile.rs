use std::str::FromStr;

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Profile {
    Coffee,
    Eatery,
}

impl Profile {
    pub const ALL: [Self; 2] = [Self::Coffee, Self::Eatery];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Coffee => "coffee",
            Self::Eatery => "eatery",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("profil {0:?} tidak dikenal")]
pub struct UnknownProfile(pub String);

impl FromStr for Profile {
    type Err = UnknownProfile;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|profile| profile.as_str() == value)
            .ok_or_else(|| UnknownProfile(value.to_owned()))
    }
}
