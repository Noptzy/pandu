use pandu_domain::area::{AreaRepository, Profile, ProfileWeights};
use pandu_domain::ports::ScoreCache;

use super::board_loader::BoardLoader;
use crate::area::error::AreaError;
use crate::area::views::AreaDetail;

pub struct GetAreaUseCase<R, C> {
    board: BoardLoader<R, C>,
}

impl<R: AreaRepository, C: ScoreCache> GetAreaUseCase<R, C> {
    pub const fn new(repository: R, cache: C) -> Self {
        Self {
            board: BoardLoader::new(repository, cache),
        }
    }

    pub async fn execute(&self, id: i16, profile: &str) -> Result<AreaDetail, AreaError> {
        let profile: Profile = profile.parse()?;
        let board = self.board.load(profile).await?;
        let weights = ProfileWeights::default_for(profile);
        board
            .iter()
            .find(|area| area.id == id)
            .map(|area| AreaDetail::new(area, &weights))
            .ok_or(AreaError::NotFound(id))
    }
}
