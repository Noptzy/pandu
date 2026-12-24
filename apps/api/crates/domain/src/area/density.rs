use std::cmp::Ordering;

use thiserror::Error;

use super::ranking::{MAX_AREAS, Rank, RankError};

pub const AREA_SCALE: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum DensityError {
    #[error("luas wilayah harus lebih dari 0 km²")]
    ZeroArea,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FnbCounts {
    pub cafe: u32,
    pub restaurant: u32,
    pub snack: u32,
}

impl FnbCounts {
    #[must_use]
    pub fn total(self) -> u64 {
        u64::from(self.cafe) + u64::from(self.restaurant) + u64::from(self.snack)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AreaDensity {
    points: u64,
    area: u64,
}

impl AreaDensity {
    pub fn new(counts: FnbCounts, area_km2_scaled: u64) -> Result<Self, DensityError> {
        if area_km2_scaled == 0 {
            return Err(DensityError::ZeroArea);
        }
        Ok(Self {
            points: counts.total(),
            area: area_km2_scaled,
        })
    }

    #[must_use]
    pub const fn points(self) -> u64 {
        self.points
    }

    #[must_use]
    pub const fn area_km2_scaled(self) -> u64 {
        self.area
    }

    #[must_use]
    pub fn per_km2(self) -> u64 {
        let area = u128::from(self.area);
        let doubled = u128::from(self.points) * u128::from(AREA_SCALE) * 2;
        u64::try_from((doubled + area) / (area * 2)).unwrap_or(u64::MAX)
    }

    fn cmp_density(self, other: Self) -> Ordering {
        let own = u128::from(self.points) * u128::from(other.area);
        let theirs = u128::from(other.points) * u128::from(self.area);
        own.cmp(&theirs)
    }
}

pub fn rank_densities(areas: &[AreaDensity]) -> Result<Vec<Rank>, RankError> {
    if areas.len() > usize::from(MAX_AREAS) {
        return Err(RankError::TooManyAreas(areas.len()));
    }
    let mut order: Vec<usize> = (0..areas.len()).collect();
    order.sort_by(|first, second| areas[*second].cmp_density(areas[*first]));
    let mut ranks = vec![Rank::new(1)?; areas.len()];
    for (position, index) in order.into_iter().enumerate() {
        ranks[index] = Rank::new(position + 1)?;
    }
    Ok(ranks)
}
