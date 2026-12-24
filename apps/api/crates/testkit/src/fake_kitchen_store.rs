use std::sync::{Arc, Mutex};

use pandu_domain::StorageError;
use pandu_domain::menu::MenuItem;
use pandu_domain::sales::Sale;

#[derive(Default)]
struct State {
    menu: Mutex<Vec<MenuItem>>,
    sales: Mutex<Vec<Sale>>,
    failure: Mutex<Option<StorageError>>,
    insert_failure: Mutex<Option<StorageError>>,
    delete_failure: Mutex<Option<StorageError>>,
    sale_read_failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeKitchenStore {
    state: Arc<State>,
}

impl FakeKitchenStore {
    pub fn seed_menu(&self, item: MenuItem) {
        self.state.menu.lock().expect("menu lock").push(item);
    }

    pub fn seed_sale(&self, sale: Sale) {
        self.state.sales.lock().expect("sales lock").push(sale);
    }

    #[must_use]
    pub fn menu_items(&self) -> Vec<MenuItem> {
        self.state.menu.lock().expect("menu lock").clone()
    }

    #[must_use]
    pub fn stored_sales(&self) -> Vec<Sale> {
        self.state.sales.lock().expect("sales lock").clone()
    }

    pub fn fail_with(&self, error: StorageError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_inserts_with(&self, error: StorageError) {
        *self.state.insert_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_deletes_with(&self, error: StorageError) {
        *self.state.delete_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_sale_reads_with(&self, error: StorageError) {
        *self.state.sale_read_failure.lock().expect("failure lock") = Some(error);
    }

    pub(crate) fn reach_sales(&self) -> Result<(), StorageError> {
        self.reach()?;
        self.state
            .sale_read_failure
            .lock()
            .expect("failure lock")
            .clone()
            .map_or(Ok(()), Err)
    }

    pub(crate) fn take_delete_failure(&self) -> Option<StorageError> {
        self.state
            .delete_failure
            .lock()
            .expect("failure lock")
            .take()
    }

    pub(crate) fn reach(&self) -> Result<(), StorageError> {
        self.state
            .failure
            .lock()
            .expect("failure lock")
            .clone()
            .map_or(Ok(()), Err)
    }

    pub(crate) fn take_insert_failure(&self) -> Option<StorageError> {
        self.state
            .insert_failure
            .lock()
            .expect("failure lock")
            .take()
    }

    pub(crate) fn change_menu<T>(&self, change: impl FnOnce(&mut Vec<MenuItem>) -> T) -> T {
        change(&mut self.state.menu.lock().expect("menu lock"))
    }

    pub(crate) fn change_sales<T>(&self, change: impl FnOnce(&mut Vec<Sale>) -> T) -> T {
        change(&mut self.state.sales.lock().expect("sales lock"))
    }
}
