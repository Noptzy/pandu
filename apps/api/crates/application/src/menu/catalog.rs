use pandu_domain::menu::MenuInput;
use pandu_domain::menu::MenuRepository;
use pandu_domain::ports::Clock;
use pandu_domain::sales::SaleRepository;
use uuid::Uuid;

use crate::ServiceFuture;
use crate::auth::AuthenticatedOwner;
use crate::menu::{
    CreateMenuItemUseCase, DeleteMenuItemUseCase, ListMenuUseCase, MenuError, MenuItemView,
    MenuListInput, MenuPage, UpdateMenuItemUseCase,
};

pub type MenuFuture<'a, T> = ServiceFuture<'a, T, MenuError>;

pub trait MenuCatalog: Send + Sync {
    fn list<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: MenuListInput,
    ) -> MenuFuture<'a, MenuPage>;

    fn create<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: MenuInput,
    ) -> MenuFuture<'a, MenuItemView>;

    fn update<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
        changes: MenuInput,
    ) -> MenuFuture<'a, MenuItemView>;

    fn delete<'a>(&'a self, owner: &'a AuthenticatedOwner, id: Uuid) -> MenuFuture<'a, ()>;
}

pub struct MenuUseCases<M, S, C> {
    list: ListMenuUseCase<M, S, C>,
    create: CreateMenuItemUseCase<M, C>,
    update: UpdateMenuItemUseCase<M, S, C>,
    delete: DeleteMenuItemUseCase<M>,
}

impl<M, S, C> MenuUseCases<M, S, C>
where
    M: MenuRepository + Clone,
    S: SaleRepository + Clone,
    C: Clock + Clone,
{
    pub fn new(menu: M, sales: S, clock: C) -> Self {
        Self {
            list: ListMenuUseCase::new(menu.clone(), sales.clone(), clock.clone()),
            create: CreateMenuItemUseCase::new(menu.clone(), clock.clone()),
            update: UpdateMenuItemUseCase::new(menu.clone(), sales, clock),
            delete: DeleteMenuItemUseCase::new(menu),
        }
    }
}

impl<M: MenuRepository, S: SaleRepository, C: Clock> MenuCatalog for MenuUseCases<M, S, C> {
    fn list<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: MenuListInput,
    ) -> MenuFuture<'a, MenuPage> {
        Box::pin(self.list.execute(owner, input))
    }

    fn create<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        input: MenuInput,
    ) -> MenuFuture<'a, MenuItemView> {
        Box::pin(self.create.execute(owner, input))
    }

    fn update<'a>(
        &'a self,
        owner: &'a AuthenticatedOwner,
        id: Uuid,
        changes: MenuInput,
    ) -> MenuFuture<'a, MenuItemView> {
        Box::pin(self.update.execute(owner, id, changes))
    }

    fn delete<'a>(&'a self, owner: &'a AuthenticatedOwner, id: Uuid) -> MenuFuture<'a, ()> {
        Box::pin(self.delete.execute(owner, id))
    }
}
