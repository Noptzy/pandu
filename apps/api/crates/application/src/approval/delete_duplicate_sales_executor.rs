use std::collections::HashSet;

use pandu_domain::approval::{ActionSummary, Actor, ApprovalAction};
use pandu_domain::sales::{SaleRecord, SaleRemover, SaleRepository};
use uuid::Uuid;

use super::action_executor::{ActionExecutor, ActionFailure};
use super::duplicate_removal_card::duplicate_removal_card;

pub struct DeleteDuplicateSalesExecutor<S> {
    sales: S,
}

fn requested(action: &ApprovalAction) -> Result<&[Uuid], ActionFailure> {
    match action {
        ApprovalAction::DeleteDuplicateSales { sale_ids } => Ok(sale_ids),
        _ => Err(ActionFailure::Unavailable(action.kind())),
    }
}

impl<S: SaleRepository> DeleteDuplicateSalesExecutor<S> {
    pub const fn new(sales: S) -> Self {
        Self { sales }
    }

    async fn still_extra(
        &self,
        business_id: Uuid,
        wanted: &[Uuid],
    ) -> Result<Vec<SaleRecord>, ActionFailure> {
        let wanted: HashSet<&Uuid> = wanted.iter().collect();
        let mut copies = self.sales.redundant(business_id).await?;
        copies.retain(|copy| wanted.contains(&copy.sale.id));
        Ok(copies)
    }
}

impl<U, S> ActionExecutor<U> for DeleteDuplicateSalesExecutor<S>
where
    U: Send,
    S: SaleRepository + SaleRemover<U>,
{
    async fn describe(
        &self,
        business_id: Uuid,
        action: &ApprovalAction,
    ) -> Result<ActionSummary, ActionFailure> {
        let wanted = requested(action)?;
        let copies = self.still_extra(business_id, wanted).await?;
        Ok(duplicate_removal_card(wanted.len(), &copies))
    }

    async fn execute(
        &self,
        unit: &mut U,
        actor: Actor,
        action: &ApprovalAction,
    ) -> Result<(), ActionFailure> {
        let wanted = requested(action)?;
        self.sales
            .delete_extra_copies_within(unit, actor.business_id, wanted)
            .await?;
        Ok(())
    }
}
