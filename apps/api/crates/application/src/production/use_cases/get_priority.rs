use pandu_domain::calendar::{business_date, plan_date};
use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::Clock;
use pandu_domain::production::{ProductionRepository, SalesWindow, prioritise};
use pandu_domain::sales::SaleRepository;

use crate::auth::owner::AuthenticatedOwner;
use crate::production::error::ProductionError;
use crate::production::views::PriorityReport;

pub struct GetPriorityUseCase<M, S, R, C> {
    menu: M,
    sales: S,
    production: R,
    clock: C,
}

impl<M, S, R, C> GetPriorityUseCase<M, S, R, C>
where
    M: MenuRepository,
    S: SaleRepository,
    R: ProductionRepository,
    C: Clock,
{
    pub const fn new(menu: M, sales: S, production: R, clock: C) -> Self {
        Self {
            menu,
            sales,
            production,
            clock,
        }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
    ) -> Result<PriorityReport, ProductionError> {
        let now = self.clock.now();
        let window = SalesWindow::ending(business_date(now));
        let setting = self
            .production
            .find_weights(owner.business_id)
            .await?
            .unwrap_or_default();
        let menu = self.menu.list(owner.business_id).await?;
        let units = self
            .sales
            .daily_units(owner.business_id, window.from, window.to)
            .await?;
        let summary = window.summarise(&units);
        Ok(PriorityReport {
            plan_date: plan_date(now),
            sales_rows: summary.rows,
            items: prioritise(&menu, &summary, &setting.weights())?,
            setting,
        })
    }
}
