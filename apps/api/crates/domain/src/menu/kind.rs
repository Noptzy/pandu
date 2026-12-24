use std::str::FromStr;

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Drink,
    Food,
    Snack,
    Other,
}

impl Category {
    pub const ALL: [Self; 4] = [Self::Drink, Self::Food, Self::Snack, Self::Other];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Drink => "minuman",
            Self::Food => "makanan",
            Self::Snack => "camilan",
            Self::Other => "lainnya",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Unit {
    Portion,
    Glass,
    Piece,
}

impl Unit {
    pub const ALL: [Self; 3] = [Self::Portion, Self::Glass, Self::Piece];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Portion => "porsi",
            Self::Glass => "gelas",
            Self::Piece => "pcs",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("kategori {0:?} tidak dikenal")]
pub struct UnknownCategory(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("satuan {0:?} tidak dikenal")]
pub struct UnknownUnit(pub String);

impl FromStr for Category {
    type Err = UnknownCategory;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|category| category.as_str() == value)
            .ok_or_else(|| UnknownCategory(value.to_owned()))
    }
}

impl FromStr for Unit {
    type Err = UnknownUnit;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|unit| unit.as_str() == value)
            .ok_or_else(|| UnknownUnit(value.to_owned()))
    }
}
