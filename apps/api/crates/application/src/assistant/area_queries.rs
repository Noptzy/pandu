use std::pin::Pin;

use pandu_domain::area::{AreaRepository, Profile, ScoredArea};
use pandu_domain::ports::ScoreCache;

use super::tool_error::ToolError;
use crate::area::use_cases::board_loader::BoardLoader;
use crate::area::{AreaComparison, AreaDetail, CompareAreasUseCase, GetAreaUseCase};

pub type QueryFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, ToolError>> + Send + 'a>>;

pub trait AreaQueries: Send + Sync {
    fn board(&self, profile: Profile) -> QueryFuture<'_, Vec<ScoredArea>>;

    fn detail(&self, id: i16, profile: Profile) -> QueryFuture<'_, AreaDetail>;

    fn compare<'a>(&'a self, ids: &'a [i16], profile: Profile) -> QueryFuture<'a, AreaComparison>;
}

pub struct AreaQueryService<R, C> {
    board: BoardLoader<R, C>,
    detail: GetAreaUseCase<R, C>,
    comparison: CompareAreasUseCase<R, C>,
}

impl<R: AreaRepository + Clone, C: ScoreCache + Clone> AreaQueryService<R, C> {
    pub fn new(repository: R, cache: C) -> Self {
        Self {
            board: BoardLoader::new(repository.clone(), cache.clone()),
            detail: GetAreaUseCase::new(repository.clone(), cache.clone()),
            comparison: CompareAreasUseCase::new(repository, cache),
        }
    }
}

impl<R: AreaRepository, C: ScoreCache> AreaQueries for AreaQueryService<R, C> {
    fn board(&self, profile: Profile) -> QueryFuture<'_, Vec<ScoredArea>> {
        Box::pin(async move { Ok(self.board.load(profile).await?) })
    }

    fn detail(&self, id: i16, profile: Profile) -> QueryFuture<'_, AreaDetail> {
        Box::pin(async move { Ok(self.detail.execute(id, profile.as_str()).await?) })
    }

    fn compare<'a>(&'a self, ids: &'a [i16], profile: Profile) -> QueryFuture<'a, AreaComparison> {
        Box::pin(async move { Ok(self.comparison.execute(ids, profile.as_str()).await?) })
    }
}
