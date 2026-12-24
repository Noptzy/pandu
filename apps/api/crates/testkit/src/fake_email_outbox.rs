use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{EmailOutbox, EmailRequest, QueuedEmail};
use uuid::Uuid;

#[derive(Clone)]
struct Entry {
    queued: QueuedEmail,
    available_at: DateTime<Utc>,
}

#[derive(Default)]
struct State {
    entries: Mutex<Vec<Entry>>,
    next_failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeEmailOutbox {
    state: Arc<State>,
}

impl FakeEmailOutbox {
    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn push(&self, id: Uuid, request: EmailRequest, available_at: DateTime<Utc>) {
        let queued = QueuedEmail {
            id,
            request,
            attempts: 0,
        };
        self.state
            .entries
            .lock()
            .expect("entries lock")
            .push(Entry {
                queued,
                available_at,
            });
    }

    #[must_use]
    pub fn requests(&self) -> Vec<EmailRequest> {
        self.entries()
            .into_iter()
            .map(|entry| entry.queued.request)
            .collect()
    }

    #[must_use]
    pub fn next_available_at(&self) -> Option<DateTime<Utc>> {
        self.entries().iter().map(|entry| entry.available_at).min()
    }

    fn entries(&self) -> Vec<Entry> {
        self.state.entries.lock().expect("entries lock").clone()
    }

    fn check(&self) -> Result<(), StorageError> {
        match self.state.next_failure.lock().expect("failure lock").take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn lease(
        &self,
        now: DateTime<Utc>,
        leased_until: DateTime<Utc>,
    ) -> Result<Option<QueuedEmail>, StorageError> {
        self.check()?;
        let mut entries = self.state.entries.lock().expect("entries lock");
        let next = entries
            .iter_mut()
            .filter(|entry| entry.available_at <= now)
            .min_by_key(|entry| entry.available_at);
        Ok(next.map(|entry| {
            entry.queued.attempts += 1;
            entry.available_at = leased_until;
            entry.queued.clone()
        }))
    }

    fn drop_entry(&self, id: Uuid) -> Result<(), StorageError> {
        self.check()?;
        let mut entries = self.state.entries.lock().expect("entries lock");
        entries.retain(|entry| entry.queued.id != id);
        Ok(())
    }

    fn delay(&self, id: Uuid, available_at: DateTime<Utc>) -> Result<(), StorageError> {
        self.check()?;
        let mut entries = self.state.entries.lock().expect("entries lock");
        for entry in entries.iter_mut().filter(|entry| entry.queued.id == id) {
            entry.available_at = available_at;
        }
        Ok(())
    }
}

impl EmailOutbox for FakeEmailOutbox {
    fn enqueue(
        &self,
        id: Uuid,
        request: &EmailRequest,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        let outcome = self.check().map(|()| self.push(id, request.clone(), now));
        std::future::ready(outcome)
    }

    fn claim(
        &self,
        now: DateTime<Utc>,
        leased_until: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<QueuedEmail>, StorageError>> + Send {
        std::future::ready(self.lease(now, leased_until))
    }

    fn remove(&self, id: Uuid) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.drop_entry(id))
    }

    fn postpone(
        &self,
        id: Uuid,
        available_at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.delay(id, available_at))
    }
}
