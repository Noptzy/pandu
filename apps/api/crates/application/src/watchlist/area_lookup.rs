use pandu_domain::StorageError;
use pandu_domain::area::{AreaRepository, Profile, ScoredArea};
use pandu_domain::ports::ScoreCache;

use crate::area::AreaError;
use crate::area::use_cases::board_loader::BoardLoader;

pub struct AreaLookup<R, C> {
    board: BoardLoader<R, C>,
}

impl<R: AreaRepository, C: ScoreCache> AreaLookup<R, C> {
    pub const fn new(repository: R, cache: C) -> Self {
        Self {
            board: BoardLoader::new(repository, cache),
        }
    }

    pub async fn board(&self, profile: Profile) -> Result<Vec<ScoredArea>, StorageError> {
        self.board.load(profile).await.map_err(|error| match error {
            AreaError::Infrastructure(storage) => storage,
            other => StorageError::Corrupt(other.to_string()),
        })
    }
}
