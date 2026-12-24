use chrono::NaiveDate;
use pandu_domain::approval::{ActionSummary, Actor, ApprovalAction, ProductionLine};
use pandu_domain::menu::{MenuItem, MenuRepository};
use pandu_domain::ports::Clock;
use pandu_domain::production::{PlanLine, PlanWriter, ProductionPlan, plan_lines};
use uuid::Uuid;

use super::action_executor::{ActionExecutor, ActionFailure};
use super::production_plan_card::production_plan_card;

pub struct SaveProductionPlanExecutor<M, W, C> {
    menu: M,
    plans: W,
    clock: C,
}

fn requested(action: &ApprovalAction) -> Result<(NaiveDate, &[ProductionLine]), ActionFailure> {
    match action {
        ApprovalAction::SaveProductionPlan { plan_date, lines } => Ok((*plan_date, lines)),
        _ => Err(ActionFailure::Unavailable(action.kind())),
    }
}

impl<M: MenuRepository, W, C: Clock> SaveProductionPlanExecutor<M, W, C> {
    pub const fn new(menu: M, plans: W, clock: C) -> Self {
        Self { menu, plans, clock }
    }

    async fn known(
        &self,
        business_id: Uuid,
        wanted: &[ProductionLine],
    ) -> Result<(Vec<MenuItem>, Vec<PlanLine>), ActionFailure> {
        let menu = self.menu.list(business_id).await?;
        let lines = plan_lines(&menu, wanted);
        if lines.is_empty() {
            return Err(ActionFailure::MenuGone);
        }
        Ok((menu, lines))
    }
}

impl<U, M, W, C> ActionExecutor<U> for SaveProductionPlanExecutor<M, W, C>
where
    U: Send,
    M: MenuRepository,
    W: PlanWriter<U>,
    C: Clock,
{
    async fn describe(
        &self,
        business_id: Uuid,
        action: &ApprovalAction,
    ) -> Result<ActionSummary, ActionFailure> {
        let (plan_date, wanted) = requested(action)?;
        let (menu, lines) = self.known(business_id, wanted).await?;
        Ok(production_plan_card(plan_date, &menu, &lines))
    }

    async fn execute(
        &self,
        unit: &mut U,
        actor: Actor,
        action: &ApprovalAction,
    ) -> Result<(), ActionFailure> {
        let (plan_date, wanted) = requested(action)?;
        let (_, lines) = self.known(actor.business_id, wanted).await?;
        if lines.len() != wanted.len() {
            return Err(ActionFailure::MenuGone);
        }
        let plan = ProductionPlan {
            id: Uuid::now_v7(),
            business_id: actor.business_id,
            plan_date,
            approved_at: self.clock.now(),
            lines,
        };
        self.plans.insert_within(unit, &plan).await?;
        Ok(())
    }
}
