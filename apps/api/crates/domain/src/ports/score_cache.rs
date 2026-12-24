use crate::StorageError;
use crate::area::{Profile, ScoredArea};

pub trait ScoreCache: Send + Sync {
    fn get(
        &self,
        profile: Profile,
    ) -> impl Future<Output = Result<Option<Vec<ScoredArea>>, StorageError>> + Send;

    fn put(
        &self,
        profile: Profile,
        areas: &[ScoredArea],
    ) -> impl Future<Output = Result<(), StorageError>> + Send;
}
