use pandu_domain::area::Profile;
use pandu_domain::watchlist::SavedBy;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum BusinessProfileCode {
    Kopi,
    Makan,
}

impl From<Profile> for BusinessProfileCode {
    fn from(profile: Profile) -> Self {
        match profile {
            Profile::Coffee => Self::Kopi,
            Profile::Eatery => Self::Makan,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum SavedByCode {
    Owner,
    Assistant,
}

impl From<SavedBy> for SavedByCode {
    fn from(saved_by: SavedBy) -> Self {
        match saved_by {
            SavedBy::Owner => Self::Owner,
            SavedBy::Assistant => Self::Assistant,
        }
    }
}
