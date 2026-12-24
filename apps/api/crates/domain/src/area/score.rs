use super::factors::{FACTOR_SCALE, FactorKey, FactorSet};
use super::weights::{ProfileWeights, WEIGHT_TOTAL};

pub const POINT: u32 = FACTOR_SCALE * WEIGHT_TOTAL;
pub const SCORE_MAX: u8 = 100;
const HALF_POINT: u32 = POINT / 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AreaScore {
    exact: u32,
    rounded: u8,
    competition_factor: u32,
}

impl AreaScore {
    #[must_use]
    pub fn compute(factors: &FactorSet, weights: &ProfileWeights) -> Self {
        let exact: u32 = FactorKey::ALL
            .into_iter()
            .map(|key| factors.get(key) * weights.get(key))
            .sum();
        let rounded = u8::try_from((exact + HALF_POINT) / POINT)
            .map_or(SCORE_MAX, |value| value.min(SCORE_MAX));
        Self {
            exact,
            rounded,
            competition_factor: factors.get(FactorKey::Competition),
        }
    }

    #[must_use]
    pub const fn exact(self) -> u32 {
        self.exact
    }

    #[must_use]
    pub const fn rounded(self) -> u8 {
        self.rounded
    }

    #[must_use]
    pub const fn competition_factor(self) -> u32 {
        self.competition_factor
    }
}
