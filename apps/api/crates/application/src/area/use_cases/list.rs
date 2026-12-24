use pandu_domain::area::{AreaRepository, Profile};
use pandu_domain::ports::ScoreCache;

use super::board_loader::BoardLoader;
use crate::area::error::AreaError;
use crate::area::views::AreaSummary;

pub struct ListAreasUseCase<R, C> {
    board: BoardLoader<R, C>,
}

impl<R: AreaRepository, C: ScoreCache> ListAreasUseCase<R, C> {
    pub const fn new(repository: R, cache: C) -> Self {
        Self {
            board: BoardLoader::new(repository, cache),
        }
    }

    pub async fn execute(&self, profile: &str) -> Result<Vec<AreaSummary>, AreaError> {
        let profile: Profile = profile.parse()?;
        let board = self.board.load(profile).await?;
        Ok(board.iter().map(AreaSummary::from).collect())
    }
}
