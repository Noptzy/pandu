use pandu_domain::menu::{MenuFields, MenuInput, MenuItem, MenuRepository};
use pandu_domain::ports::Clock;
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::menu::error::MenuError;
use crate::menu::views::MenuItemView;

pub const MAX_MENU_ITEMS: usize = 500;

pub struct CreateMenuItemUseCase<M, C> {
    menu: M,
    clock: C,
}

impl<M: MenuRepository, C: Clock> CreateMenuItemUseCase<M, C> {
    pub const fn new(menu: M, clock: C) -> Self {
        Self { menu, clock }
    }

    pub async fn execute(
        &self,
        owner: &AuthenticatedOwner,
        input: MenuInput,
    ) -> Result<MenuItemView, MenuError> {
        let fields = MenuFields::check(&input).map_err(MenuError::InvalidInput)?;
        if self.menu.list(owner.business_id).await?.len() >= MAX_MENU_ITEMS {
            return Err(MenuError::Full);
        }
        let item = MenuItem::create(Uuid::now_v7(), owner.business_id, fields, self.clock.now());
        self.menu.insert(&item).await?;
        Ok(MenuItemView {
            item,
            sales_count: 0,
            daily_sales: 0.0,
        })
    }
}
