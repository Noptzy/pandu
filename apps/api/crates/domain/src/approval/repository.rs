use uuid::Uuid;

use crate::StorageError;
use crate::approval::{Approval, ApprovalRecord, StatusFilter};

pub trait ApprovalRepository: Send + Sync {
    type Unit: Send;

    fn insert(
        &self,
        record: &ApprovalRecord,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn list(
        &self,
        business_id: Uuid,
        filter: StatusFilter,
    ) -> impl Future<Output = Result<Vec<ApprovalRecord>, StorageError>> + Send;

    fn lock(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<(Self::Unit, ApprovalRecord)>, StorageError>> + Send;

    fn decide(
        &self,
        unit: Self::Unit,
        approval: &Approval,
    ) -> impl Future<Output = Result<Option<String>, StorageError>> + Send;
}
