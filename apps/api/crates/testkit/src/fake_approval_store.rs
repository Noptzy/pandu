use std::cmp::Reverse;
use std::collections::HashMap;
use std::future::ready;
use std::sync::{Arc, Mutex};

use pandu_domain::StorageError;
use pandu_domain::approval::{
    APPROVAL_LIST_LIMIT, ApprovalRecord, ApprovalRepository, StatusFilter,
};
use pandu_domain::approval::{Approval, ApprovalStatus};
use uuid::Uuid;

use crate::fake_unit::FakeUnit;

#[derive(Default)]
struct State {
    records: Mutex<Vec<ApprovalRecord>>,
    names: Mutex<HashMap<Uuid, String>>,
    next_failure: Mutex<Option<StorageError>>,
    decide_failure: Mutex<Option<StorageError>>,
    row_lock: Arc<tokio::sync::Mutex<()>>,
}

#[derive(Clone, Default)]
pub struct FakeApprovalStore {
    state: Arc<State>,
}

impl FakeApprovalStore {
    #[must_use]
    pub fn named(self, user_id: Uuid, name: &str) -> Self {
        self.state
            .names
            .lock()
            .expect("names lock")
            .insert(user_id, name.to_owned());
        self
    }

    pub fn seed(&self, record: ApprovalRecord) {
        self.state
            .records
            .lock()
            .expect("records lock")
            .push(record);
    }

    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_next_decide_with(&self, error: StorageError) {
        *self.state.decide_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn get(&self, id: Uuid) -> Option<ApprovalRecord> {
        self.all()
            .into_iter()
            .find(|record| record.approval.id() == id)
    }

    #[must_use]
    pub fn all(&self) -> Vec<ApprovalRecord> {
        self.state.records.lock().expect("records lock").clone()
    }

    fn failure(&self) -> Result<(), StorageError> {
        let failure = self.state.next_failure.lock().expect("failure lock").take();
        failure.map_or(Ok(()), Err)
    }

    fn select(&self, business_id: Uuid, filter: StatusFilter) -> Vec<ApprovalRecord> {
        let mut found: Vec<ApprovalRecord> = self
            .all()
            .into_iter()
            .filter(|record| record.approval.business_id() == business_id)
            .filter(|record| match filter {
                StatusFilter::All => true,
                StatusFilter::Pending => record.approval.status() == ApprovalStatus::Pending,
                StatusFilter::Decided => record.approval.status() != ApprovalStatus::Pending,
            })
            .collect();
        found.sort_by_key(|record| {
            let decided = record.approval.state().decision().map(|d| d.decided_at);
            match filter {
                StatusFilter::Decided => Reverse(decided),
                _ => Reverse(Some(record.approval.requested_at())),
            }
        });
        found.truncate(usize::try_from(APPROVAL_LIST_LIMIT).expect("small limit"));
        found
    }

    fn finish(&self, unit: FakeUnit, approval: &Approval) -> Result<Option<String>, StorageError> {
        let failure = self
            .state
            .decide_failure
            .lock()
            .expect("failure lock")
            .take();
        if let Some(error) = failure {
            return Err(error);
        }
        let name = self.replace(approval);
        unit.commit();
        Ok(name)
    }

    fn replace(&self, approval: &Approval) -> Option<String> {
        let decided_by = approval.state().decision().map(|d| d.decided_by);
        let name = decided_by.and_then(|id| {
            let names = self.state.names.lock().expect("names lock");
            names.get(&id).cloned()
        });
        let mut records = self.state.records.lock().expect("records lock");
        if let Some(stored) = records
            .iter_mut()
            .find(|r| r.approval.id() == approval.id())
        {
            stored.approval = approval.clone();
            stored.decided_by_name.clone_from(&name);
        }
        name
    }
}

impl ApprovalRepository for FakeApprovalStore {
    type Unit = FakeUnit;

    fn insert(
        &self,
        record: &ApprovalRecord,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        ready(self.failure().map(|()| self.seed(record.clone())))
    }

    fn list(
        &self,
        business_id: Uuid,
        filter: StatusFilter,
    ) -> impl Future<Output = Result<Vec<ApprovalRecord>, StorageError>> + Send {
        ready(self.failure().map(|()| self.select(business_id, filter)))
    }

    async fn lock(
        &self,
        business_id: Uuid,
        id: Uuid,
    ) -> Result<Option<(FakeUnit, ApprovalRecord)>, StorageError> {
        let guard = Arc::clone(&self.state.row_lock).lock_owned().await;
        self.failure()?;
        Ok(self
            .get(id)
            .filter(|record| record.approval.business_id() == business_id)
            .map(|record| (FakeUnit::locked(guard), record)))
    }

    fn decide(
        &self,
        unit: FakeUnit,
        approval: &Approval,
    ) -> impl Future<Output = Result<Option<String>, StorageError>> + Send {
        ready(self.finish(unit, approval))
    }
}
