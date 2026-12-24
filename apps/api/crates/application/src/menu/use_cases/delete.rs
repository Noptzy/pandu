use pandu_domain::menu::MenuRepository;
use uuid::Uuid;

use crate::auth::owner::AuthenticatedOwner;
use crate::menu::error::MenuError;

pub struct DeleteMenuItemUseCase<M> {
    menu: M,
}

impl<M: MenuRepository> DeleteMenuItemUseCase<M> {
    pub const fn new(menu: M) -> Self {
        Self { menu }
    }

    pub async fn execute(&self, owner: &AuthenticatedOwner, id: Uuid) -> Result<(), MenuError> {
        if self.menu.delete(owner.business_id, id).await? {
            Ok(())
        } else {
            Err(MenuError::NotFound)
        }
    }
}
