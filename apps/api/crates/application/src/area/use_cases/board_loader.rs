use pandu_domain::area::{AreaRepository, Profile, ScoredArea};
use pandu_domain::ports::ScoreCache;

use crate::area::error::AreaError;
use crate::area::scoring::score_areas;

pub struct BoardLoader<R, C> {
    repository: R,
    cache: C,
}

impl<R: AreaRepository, C: ScoreCache> BoardLoader<R, C> {
    pub const fn new(repository: R, cache: C) -> Self {
        Self { repository, cache }
    }

    pub async fn load(&self, profile: Profile) -> Result<Vec<ScoredArea>, AreaError> {
        if let Ok(Some(cached)) = self.cache.get(profile).await {
            return Ok(cached);
        }
        let records = self.repository.list(profile).await?;
        let board = score_areas(profile, records)?;
        if !board.is_empty() {
            self.cache.put(profile, &board).await.ok();
        }
        Ok(board)
    }
}
