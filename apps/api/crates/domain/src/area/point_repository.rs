use crate::StorageError;
use crate::area::MapPoints;

pub trait MapPointRepository: Send + Sync {
    fn list(&self) -> impl Future<Output = Result<MapPoints, StorageError>> + Send;
}
