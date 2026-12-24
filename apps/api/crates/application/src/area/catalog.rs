use pandu_domain::area::AreaRepository;
use pandu_domain::ports::ScoreCache;

use crate::ServiceFuture;
use crate::area::AreaError;
use crate::area::{
    AreaComparison, AreaDetail, AreaSummary, CompareAreasUseCase, GetAreaUseCase, ListAreasUseCase,
};

pub type AreaFuture<'a, T> = ServiceFuture<'a, T, AreaError>;

pub trait AreaCatalog: Send + Sync {
    fn list<'a>(&'a self, profile: &'a str) -> AreaFuture<'a, Vec<AreaSummary>>;

    fn get<'a>(&'a self, id: i16, profile: &'a str) -> AreaFuture<'a, AreaDetail>;

    fn compare<'a>(&'a self, ids: &'a [i16], profile: &'a str) -> AreaFuture<'a, AreaComparison>;
}

pub struct AreaUseCases<R, C> {
    list: ListAreasUseCase<R, C>,
    get: GetAreaUseCase<R, C>,
    compare: CompareAreasUseCase<R, C>,
}

impl<R: AreaRepository + Clone, C: ScoreCache + Clone> AreaUseCases<R, C> {
    pub fn new(repository: R, cache: C) -> Self {
        Self {
            list: ListAreasUseCase::new(repository.clone(), cache.clone()),
            get: GetAreaUseCase::new(repository.clone(), cache.clone()),
            compare: CompareAreasUseCase::new(repository, cache),
        }
    }
}

impl<R: AreaRepository, C: ScoreCache> AreaCatalog for AreaUseCases<R, C> {
    fn list<'a>(&'a self, profile: &'a str) -> AreaFuture<'a, Vec<AreaSummary>> {
        Box::pin(self.list.execute(profile))
    }

    fn get<'a>(&'a self, id: i16, profile: &'a str) -> AreaFuture<'a, AreaDetail> {
        Box::pin(self.get.execute(id, profile))
    }

    fn compare<'a>(&'a self, ids: &'a [i16], profile: &'a str) -> AreaFuture<'a, AreaComparison> {
        Box::pin(self.compare.execute(ids, profile))
    }
}
