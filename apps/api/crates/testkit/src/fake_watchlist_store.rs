use std::cmp::Reverse;
use std::collections::HashMap;
use std::future::ready;
use std::sync::{Arc, Mutex};

use pandu_domain::StorageError;
use pandu_domain::watchlist::WatchlistItem;
use pandu_domain::watchlist::{Insertion, WatchlistEntry, WatchlistRepository, WatchlistWriter};
use uuid::Uuid;

use crate::fake_unit::FakeUnit;

const UNNAMED: &str = "Pemilik";

#[derive(Default)]
struct State {
    items: Mutex<Vec<WatchlistItem>>,
    names: Mutex<HashMap<Uuid, String>>,
    next_failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeWatchlistStore {
    state: Arc<State>,
}

fn same_spot(left: &WatchlistItem, right: &WatchlistItem) -> bool {
    left.business_id == right.business_id
        && left.area_id == right.area_id
        && left.profile == right.profile
}

impl FakeWatchlistStore {
    #[must_use]
    pub fn named(self, user_id: Uuid, name: &str) -> Self {
        self.state
            .names
            .lock()
            .expect("names lock")
            .insert(user_id, name.to_owned());
        self
    }

    pub fn seed(&self, item: WatchlistItem) {
        self.add_once(item);
    }

    fn add_once(&self, item: WatchlistItem) -> bool {
        let mut items = self.state.items.lock().expect("items lock");
        if items.iter().any(|stored| same_spot(stored, &item)) {
            return false;
        }
        items.push(item);
        true
    }

    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn items(&self) -> Vec<WatchlistItem> {
        self.state.items.lock().expect("items lock").clone()
    }

    fn name_of(&self, user_id: Uuid) -> String {
        let names = self.state.names.lock().expect("names lock");
        names
            .get(&user_id)
            .cloned()
            .unwrap_or_else(|| UNNAMED.to_owned())
    }

    fn entries(&self, business_id: Uuid) -> Vec<WatchlistEntry> {
        let mut items = self.items();
        items.retain(|item| item.business_id == business_id);
        items.sort_by_key(|item| Reverse(item.created_at));
        items
            .into_iter()
            .map(|item| WatchlistEntry {
                saved_by_name: self.name_of(item.saved_by_user),
                item,
            })
            .collect()
    }

    fn save(&self, item: &WatchlistItem) -> Insertion {
        if self.add_once(item.clone()) {
            Insertion::Saved {
                saved_by_name: self.name_of(item.saved_by_user),
            }
        } else {
            Insertion::Duplicate
        }
    }

    fn remove(&self, business_id: Uuid, id: Uuid) -> bool {
        let mut items = self.state.items.lock().expect("items lock");
        let before = items.len();
        items.retain(|item| !(item.id == id && item.business_id == business_id));
        items.len() < before
    }

    fn failure(&self) -> Result<(), StorageError> {
        let failure = self.state.next_failure.lock().expect("failure lock").take();
        failure.map_or(Ok(()), Err)
    }
}

impl WatchlistRepository for FakeWatchlistStore {
    fn list(
        &self,
        business_id: Uuid,
    ) -> impl Future<Output = Result<Vec<WatchlistEntry>, StorageError>> + Send {
        ready(self.failure().map(|()| self.entries(business_id)))
    }

    fn insert(
        &self,
        item: &WatchlistItem,
    ) -> impl Future<Output = Result<Insertion, StorageError>> + Send {
        ready(self.failure().map(|()| self.save(item)))
    }

    fn delete(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> impl Future<Output = Result<bool, StorageError>> + Send {
        ready(self.failure().map(|()| self.remove(business_id, id)))
    }
}

impl WatchlistWriter<FakeUnit> for FakeWatchlistStore {
    fn insert_within(
        &self,
        unit: &mut FakeUnit,
        item: &WatchlistItem,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.failure().map(|()| {
            let store = self.clone();
            let item = item.clone();
            unit.on_commit(move || store.seed(item));
        }))
    }
}
