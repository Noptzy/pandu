use crate::StorageError;
use crate::area::{AreaRecord, Profile};

pub trait AreaRepository: Send + Sync {
    fn list(
        &self,
        profile: Profile,
    ) -> impl Future<Output = Result<Vec<AreaRecord>, StorageError>> + Send;
}
