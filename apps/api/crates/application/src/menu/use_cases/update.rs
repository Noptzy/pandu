use pandu_domain::calendar::business_date;
use pandu_domain::menu::{MenuFields, MenuInput, MenuRepository};
use pandu_domain::ports::Clock;
use pandu_domain::production::SalesWindow;
use pandu_domain::sales::SaleRepository;
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::menu::error::MenuError;
use crate::menu::views::MenuItemView;

pub struct UpdateMenuItemUseCase<M, S, C> {
    menu: M,
    sales: S,
    clock: C,
}

impl<M: MenuRepository, S: SaleRepository, C: Clock> UpdateMenuItemUseCase<M, S, C> {
    pub const fn new(menu: M, sales: S, clock: C) -> Self {
        Self { menu, sales, clock }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        id: Uuid,
        changes: MenuInput,
    ) -> Result<MenuItemView, MenuError> {
        let current = self
            .menu
            .find(owner.business_id, id)
            .await?
            .ok_or(MenuError::NotFound)?;
        let fields =
            MenuFields::check(&changes.over(&current.fields)).map_err(MenuError::InvalidInput)?;
        let now = self.clock.now();
        let item = current.changed(fields, now);
        let window = SalesWindow::ending(business_date(now));
        let units = self
            .sales
            .daily_units(owner.business_id, window.from, window.to)
            .await?;
        let sales_count = self
            .sales
            .counts_by_menu_item(owner.business_id)
            .await?
            .into_iter()
            .find(|(menu_item_id, _)| *menu_item_id == id)
            .map_or(0, |(_, count)| count);
        self.menu.update(&item).await?;
        Ok(MenuItemView {
            daily_sales: window.summarise(&units).daily_rate(id),
            sales_count,
            item,
        })
    }
}
