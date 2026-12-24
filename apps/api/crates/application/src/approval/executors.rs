use pandu_domain::approval::{ActionKind, ActionSummary, Actor, ApprovalAction};
use uuid::Uuid;

use super::action_executor::{ActionExecutor, ActionFailure};

#[derive(Debug, Clone)]
pub struct ActionExecutors<W, P, D> {
    pub save_watchlist: W,
    pub save_production_plan: P,
    pub delete_duplicate_sales: D,
}

impl<U, W, P, D> ActionExecutor<U> for ActionExecutors<W, P, D>
where
    U: Send,
    W: ActionExecutor<U>,
    P: ActionExecutor<U>,
    D: ActionExecutor<U>,
{
    async fn describe(
        &self,
        business_id: Uuid,
        action: &ApprovalAction,
    ) -> Result<ActionSummary, ActionFailure> {
        match action.kind() {
            ActionKind::SaveWatchlist => self.save_watchlist.describe(business_id, action).await,
            ActionKind::SaveProductionPlan => {
                self.save_production_plan
                    .describe(business_id, action)
                    .await
            }
            ActionKind::DeleteDuplicateSales => {
                self.delete_duplicate_sales
                    .describe(business_id, action)
                    .await
            }
        }
    }

    async fn execute(
        &self,
        unit: &mut U,
        actor: Actor,
        action: &ApprovalAction,
    ) -> Result<(), ActionFailure> {
        match action.kind() {
            ActionKind::SaveWatchlist => self.save_watchlist.execute(unit, actor, action).await,
            ActionKind::SaveProductionPlan => {
                self.save_production_plan.execute(unit, actor, action).await
            }
            ActionKind::DeleteDuplicateSales => {
                self.delete_duplicate_sales
                    .execute(unit, actor, action)
                    .await
            }
        }
    }
}
