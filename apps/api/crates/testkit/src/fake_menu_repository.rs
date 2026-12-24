use std::future::ready;

use pandu_domain::StorageError;
use pandu_domain::menu::MenuItem;
use pandu_domain::menu::{MenuRepository, MenuWriteError};
use uuid::Uuid;

use crate::fake_kitchen_store::FakeKitchenStore;

fn clashes(menu: &[MenuItem], item: &MenuItem) -> bool {
    menu.iter().any(|other| {
        other.id != item.id
            && other.business_id == item.business_id
            && other.fields.name.to_lowercase() == item.fields.name.to_lowercase()
    })
}

impl FakeKitchenStore {
    fn owned_menu(&self, business_id: Uuid) -> Result<Vec<MenuItem>, StorageError> {
        self.reach()?;
        let mut found = self.menu_items();
        found.retain(|item| item.business_id == business_id);
        found.sort_by_key(|item| (item.fields.name.clone(), item.id));
        Ok(found)
    }

    fn add_item(&self, item: &MenuItem) -> Result<(), MenuWriteError> {
        self.reach()?;
        self.change_menu(|menu| {
            if clashes(menu, item) {
                return Err(MenuWriteError::NameTaken);
            }
            menu.push(item.clone());
            Ok(())
        })
    }

    fn replace_item(&self, item: &MenuItem) -> Result<(), MenuWriteError> {
        self.reach()?;
        self.change_menu(|menu| {
            if clashes(menu, item) {
                return Err(MenuWriteError::NameTaken);
            }
            let stored = menu
                .iter_mut()
                .find(|other| other.id == item.id && other.business_id == item.business_id)
                .ok_or(MenuWriteError::Missing)?;
            *stored = item.clone();
            Ok(())
        })
    }

    fn remove_item(&self, business_id: Uuid, id: Uuid) -> Result<bool, StorageError> {
        self.reach()?;
        let removed = self.change_menu(|menu| {
            let before = menu.len();
            menu.retain(|item| item.id != id || item.business_id != business_id);
            menu.len() < before
        });
        if removed {
            self.change_sales(|sales| sales.retain(|sale| sale.facts.menu_item_id != id));
        }
        Ok(removed)
    }
}

impl MenuRepository for FakeKitchenStore {
    fn list(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<MenuItem>, StorageError>> + Send {
        ready(self.owned_menu(business_id))
    }

    fn find(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<MenuItem>, StorageError>> + Send {
        ready(
            self.owned_menu(business_id)
                .map(|menu| menu.into_iter().find(|item| item.id == id)),
        )
    }

    fn insert(&self, item: &MenuItem) -> impl Future<Output = Result<(), MenuWriteError>> + Send {
        ready(self.add_item(item))
    }

    fn update(&self, item: &MenuItem) -> impl Future<Output = Result<(), MenuWriteError>> + Send {
        ready(self.replace_item(item))
    }

    fn delete(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send {
        ready(self.remove_item(business_id, id))
    }
}
