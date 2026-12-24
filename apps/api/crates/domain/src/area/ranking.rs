use std::cmp::Reverse;

use thiserror::Error;

use super::score::AreaScore;

pub const MAX_AREAS: u8 = 30;
pub const CLASS_COUNT: u8 = 5;
pub const AREAS_PER_CLASS: u8 = MAX_AREAS / CLASS_COUNT;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RankError {
    #[error("peringkat {0} di luar 1 sampai 30")]
    OutOfRange(usize),
    #[error("{0} area melebihi batas 30 area")]
    TooManyAreas(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rank(u8);

impl Rank {
    pub fn new(value: usize) -> Result<Self, RankError> {
        u8::try_from(value)
            .ok()
            .filter(|candidate| (1..=MAX_AREAS).contains(candidate))
            .map(Self)
            .ok_or(RankError::OutOfRange(value))
    }

    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }

    #[must_use]
    pub const fn class(self) -> u8 {
        CLASS_COUNT - 1 - (self.0 - 1) / AREAS_PER_CLASS
    }
}

pub fn rank_areas(scores: &[AreaScore]) -> Result<Vec<Rank>, RankError> {
    if scores.len() > usize::from(MAX_AREAS) {
        return Err(RankError::TooManyAreas(scores.len()));
    }
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by_key(|index| {
        let score = scores[*index];
        Reverse((score.exact(), score.competition_factor()))
    });
    let mut ranks = vec![Rank(1); scores.len()];
    for (position, index) in order.into_iter().enumerate() {
        ranks[index] = Rank::new(position + 1)?;
    }
    Ok(ranks)
}
