use pandu_domain::approval::ApprovalAction;
use uuid::Uuid;

use super::error::SalesError;

pub fn draft_removal(sale_ids: Vec<Uuid>) -> Result<ApprovalAction, SalesError> {
    if sale_ids.is_empty() {
        return Err(SalesError::NoDuplicates);
    }
    Ok(ApprovalAction::DeleteDuplicateSales { sale_ids })
}
