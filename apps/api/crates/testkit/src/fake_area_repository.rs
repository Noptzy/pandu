use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::area::{AreaRecord, AreaRepository};

#[derive(Default)]
struct State {
    records: Mutex<HashMap<Profile, Vec<AreaRecord>>>,
    next_failure: Mutex<Option<StorageError>>,
    calls: AtomicUsize,
}

#[derive(Clone, Default)]
pub struct FakeAreaRepository {
    state: Arc<State>,
}

impl FakeAreaRepository {
    #[must_use]
    pub fn with_records(self, profile: Profile, records: Vec<AreaRecord>) -> Self {
        self.state
            .records
            .lock()
            .expect("records lock")
            .insert(profile, records);
        self
    }

    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn list_calls(&self) -> usize {
        self.state.calls.load(Ordering::SeqCst)
    }
}

impl FakeAreaRepository {
    fn respond(&self, profile: Profile) -> Result<Vec<AreaRecord>, StorageError> {
        self.state.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.state.next_failure.lock().expect("failure lock").take() {
            return Err(error);
        }
        let records = self.state.records.lock().expect("records lock");
        Ok(records.get(&profile).cloned().unwrap_or_default())
    }
}

impl AreaRepository for FakeAreaRepository {
    fn list(
        &self,
        profile: Profile,
    ) -> impl Future<Output = Result<Vec<AreaRecord>, StorageError>> + Send {
        std::future::ready(self.respond(profile))
    }
}
