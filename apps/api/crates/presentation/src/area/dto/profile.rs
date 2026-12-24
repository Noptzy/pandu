use pandu_domain::area::Profile;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ProfileCode {
    Coffee,
    Eatery,
}

impl From<Profile> for ProfileCode {
    fn from(profile: Profile) -> Self {
        match profile {
            Profile::Coffee => Self::Coffee,
            Profile::Eatery => Self::Eatery,
        }
    }
}
