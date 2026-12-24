use pandu_domain::area::compare::{MAX_COMPARED, MIN_COMPARED};
use pandu_domain::area::{
    AreaRepository, AreaScore, CompareEntry, Profile, ProfileWeights, ScoredArea, compare_areas,
};
use pandu_domain::ports::ScoreCache;

use super::board_loader::BoardLoader;
use crate::area::error::{AreaError, InvalidInput};
use crate::area::views::{AreaComparison, AreaDetail};

pub struct CompareAreasUseCase<R, C> {
    board: BoardLoader<R, C>,
}

fn reject_bad_ids(ids: &[i16]) -> Result<(), InvalidInput> {
    if !(MIN_COMPARED..=MAX_COMPARED).contains(&ids.len()) {
        return Err(InvalidInput::AreaCount(ids.len()));
    }
    for (position, id) in ids.iter().enumerate() {
        if ids[..position].contains(id) {
            return Err(InvalidInput::DuplicateArea(*id));
        }
    }
    Ok(())
}

fn find_all<'board>(
    board: &'board [ScoredArea],
    ids: &[i16],
) -> Result<Vec<&'board ScoredArea>, AreaError> {
    ids.iter()
        .map(|id| {
            board
                .iter()
                .find(|area| area.id == *id)
                .ok_or(AreaError::NotFound(*id))
        })
        .collect()
}

impl<R: AreaRepository, C: ScoreCache> CompareAreasUseCase<R, C> {
    pub const fn new(repository: R, cache: C) -> Self {
        Self {
            board: BoardLoader::new(repository, cache),
        }
    }

    pub async fn execute(&self, ids: &[i16], profile: &str) -> Result<AreaComparison, AreaError> {
        let profile: Profile = profile.parse()?;
        reject_bad_ids(ids)?;
        let board = self.board.load(profile).await?;
        let chosen = find_all(&board, ids)?;
        let weights = ProfileWeights::default_for(profile);
        let entries = chosen
            .iter()
            .map(|area| {
                let score = AreaScore::compute(&area.facts.factors, &weights);
                CompareEntry::new(&area.name, area.facts.factors, score)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(AreaComparison {
            profile,
            areas: chosen
                .into_iter()
                .map(|area| AreaDetail::new(area, &weights))
                .collect(),
            comparison: compare_areas(&entries)?,
        })
    }
}
