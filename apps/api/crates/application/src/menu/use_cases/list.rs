use std::collections::HashMap;

use pandu_domain::calendar::business_date;
use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::Clock;
use pandu_domain::production::SalesWindow;
use pandu_domain::sales::SaleRepository;
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::menu::error::MenuError;
use crate::menu::query::{MenuListInput, MenuSelection};
use crate::menu::views::{MenuItemView, MenuPage};

pub struct ListMenuUseCase<M, S, C> {
    menu: M,
    sales: S,
    clock: C,
}

impl<M: MenuRepository, S: SaleRepository, C: Clock> ListMenuUseCase<M, S, C> {
    pub const fn new(menu: M, sales: S, clock: C) -> Self {
        Self { menu, sales, clock }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        input: MenuListInput,
    ) -> Result<MenuPage, MenuError> {
        let selection = MenuSelection::parse(&input)?;
        let items = self.menu.list(owner.business_id).await?;
        let window = SalesWindow::ending(business_date(self.clock.now()));
        let units = self
            .sales
            .daily_units(owner.business_id, window.from, window.to)
            .await?;
        let summary = window.summarise(&units);
        let counts: HashMap<Uuid, u64> = self
            .sales
            .counts_by_menu_item(owner.business_id)
            .await?
            .into_iter()
            .collect();
        let views = items
            .into_iter()
            .map(|item| MenuItemView {
                sales_count: counts.get(&item.id).copied().unwrap_or_default(),
                daily_sales: summary.daily_rate(item.id),
                item,
            })
            .collect();
        Ok(selection.apply(views))
    }
}
