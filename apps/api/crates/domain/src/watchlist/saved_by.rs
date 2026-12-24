use std::str::FromStr;

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SavedBy {
    Owner,
    Assistant,
}

impl SavedBy {
    pub const ALL: [Self; 2] = [Self::Owner, Self::Assistant];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Assistant => "assistant",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("penyimpan {0:?} tidak dikenal")]
pub struct UnknownSavedBy(pub String);

impl FromStr for SavedBy {
    type Err = UnknownSavedBy;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|saved_by| saved_by.as_str() == value)
            .ok_or_else(|| UnknownSavedBy(value.to_owned()))
    }
}
