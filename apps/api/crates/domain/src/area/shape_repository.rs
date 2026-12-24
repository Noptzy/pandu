use crate::StorageError;
use crate::area::AreaShape;

pub trait AreaShapeRepository: Send + Sync {
    fn list(&self) -> impl Future<Output = Result<Vec<AreaShape>, StorageError>> + Send;
}
