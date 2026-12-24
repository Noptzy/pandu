use std::str::FromStr;

use thiserror::Error;

use super::weights::Weights;

const BEST_SELLING: Weights = Weights::preset([35, 15, 20, 15, 5, 10]);
const PROFIT: Weights = Weights::preset([20, 35, 10, 10, 15, 10]);
const CAPITAL_EFFICIENCY: Weights = Weights::preset([15, 15, 10, 25, 15, 20]);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Preset {
    BestSelling,
    Profit,
    CapitalEfficiency,
}

impl Preset {
    pub const ALL: [Self; 3] = [Self::BestSelling, Self::Profit, Self::CapitalEfficiency];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BestSelling => "terlaris",
            Self::Profit => "untung",
            Self::CapitalEfficiency => "modal",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::BestSelling => "Fokus terlaris",
            Self::Profit => "Fokus keuntungan",
            Self::CapitalEfficiency => "Fokus efisiensi modal",
        }
    }

    #[must_use]
    pub const fn weights(self) -> Weights {
        match self {
            Self::BestSelling => BEST_SELLING,
            Self::Profit => PROFIT,
            Self::CapitalEfficiency => CAPITAL_EFFICIENCY,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("pilihan bobot {0:?} tidak dikenal")]
pub struct UnknownPreset(pub String);

impl FromStr for Preset {
    type Err = UnknownPreset;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|preset| preset.as_str() == value)
            .ok_or_else(|| UnknownPreset(value.to_owned()))
    }
}
