use std::collections::HashMap;
use std::future::ready;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pandu_domain::StorageError;
use pandu_domain::ports::{ImportStore, PendingImport};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPreview {
    pub token: String,
    pub pending: PendingImport,
    pub time_to_live: Duration,
}

#[derive(Default)]
struct State {
    previews: Mutex<HashMap<Uuid, StoredPreview>>,
    failure: Mutex<Option<StorageError>>,
    issued: Mutex<usize>,
}

#[derive(Clone, Default)]
pub struct FakeImportStore {
    state: Arc<State>,
}

impl FakeImportStore {
    pub fn fail_with(&self, error: StorageError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    pub fn seed(&self, business_id: Uuid, preview: StoredPreview) {
        let mut previews = self.state.previews.lock().expect("previews lock");
        previews.insert(business_id, preview);
    }

    #[must_use]
    pub fn preview_of(&self, business_id: Uuid) -> Option<StoredPreview> {
        let previews = self.state.previews.lock().expect("previews lock");
        previews.get(&business_id).cloned()
    }

    fn reach(&self) -> Result<(), StorageError> {
        let failure = self.state.failure.lock().expect("failure lock");
        failure.clone().map_or(Ok(()), Err)
    }

    fn issue(&self) -> String {
        let mut issued = self.state.issued.lock().expect("counter lock");
        *issued += 1;
        format!("token-{}", *issued)
    }

    fn redeem(&self, business_id: Uuid, token: &str) -> Option<PendingImport> {
        let mut previews = self.state.previews.lock().expect("previews lock");
        if previews.get(&business_id)?.token != token {
            return None;
        }
        previews.remove(&business_id).map(|found| found.pending)
    }
}

impl ImportStore for FakeImportStore {
    fn put(
        &self,
        business_id: Uuid,
        pending: &PendingImport,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<String, StorageError>> + Send {
        ready(self.reach().map(|()| {
            let token = self.issue();
            let preview = StoredPreview {
                token: token.clone(),
                pending: pending.clone(),
                time_to_live,
            };
            self.seed(business_id, preview);
            token
        }))
    }

    fn take(
        &self,
        business_id: Uuid,
        token: &str,
    ) -> impl Future<Output = Result<Option<PendingImport>, StorageError>> + Send {
        ready(self.reach().map(|()| self.redeem(business_id, token)))
    }

    fn restore(
        &self,
        business_id: Uuid,
        token: &str,
        pending: &PendingImport,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.reach().map(|()| {
            if self.preview_of(business_id).is_none() {
                let preview = StoredPreview {
                    token: token.to_owned(),
                    pending: pending.clone(),
                    time_to_live,
                };
                self.seed(business_id, preview);
            }
        }))
    }
}
