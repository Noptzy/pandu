use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::EmailRequest;
use pandu_domain::user::PasswordHash;
use pandu_domain::user::{PasswordResetRepository, ResetToken};
use uuid::Uuid;

use crate::fake_email_outbox::FakeEmailOutbox;
use crate::fake_user_store::FakeUserStore;

#[derive(Clone)]
struct Entry {
    token: String,
    user_id: Uuid,
    expires_at: DateTime<Utc>,
    used_at: Option<DateTime<Utc>>,
}

#[derive(Default)]
struct State {
    entries: Mutex<Vec<Entry>>,
    next_failure: Mutex<Option<StorageError>>,
}

#[derive(Clone)]
pub struct FakePasswordResetStore {
    state: Arc<State>,
    users: FakeUserStore,
    outbox: FakeEmailOutbox,
}

impl FakePasswordResetStore {
    #[must_use]
    pub fn new(users: FakeUserStore, outbox: FakeEmailOutbox) -> Self {
        Self {
            state: Arc::default(),
            users,
            outbox,
        }
    }

    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn rows_for(&self, user_id: Uuid) -> usize {
        self.entries_of(user_id).len()
    }

    #[must_use]
    pub fn pending_for(&self, user_id: Uuid) -> usize {
        self.entries_of(user_id)
            .iter()
            .filter(|entry| entry.used_at.is_none())
            .count()
    }

    #[must_use]
    pub fn expires_at(&self, token: &ResetToken) -> Option<DateTime<Utc>> {
        self.entry_of(token).map(|entry| entry.expires_at)
    }

    #[must_use]
    pub fn used_at(&self, token: &ResetToken) -> Option<DateTime<Utc>> {
        self.entry_of(token).and_then(|entry| entry.used_at)
    }

    fn entries_of(&self, user_id: Uuid) -> Vec<Entry> {
        let entries = self.state.entries.lock().expect("entries lock");
        entries
            .iter()
            .filter(|entry| entry.user_id == user_id)
            .cloned()
            .collect()
    }

    fn entry_of(&self, token: &ResetToken) -> Option<Entry> {
        let entries = self.state.entries.lock().expect("entries lock");
        entries
            .iter()
            .find(|entry| entry.token == token.expose())
            .cloned()
    }

    fn check(&self) -> Result<(), StorageError> {
        match self.state.next_failure.lock().expect("failure lock").take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn insert(
        &self,
        user_id: Uuid,
        token: &ResetToken,
        issued_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        self.check()?;
        let mut entries = self.state.entries.lock().expect("entries lock");
        for entry in entries
            .iter_mut()
            .filter(|entry| entry.user_id == user_id && entry.used_at.is_none())
        {
            entry.used_at = Some(issued_at);
        }
        entries.push(Entry {
            token: token.expose().to_owned(),
            user_id,
            expires_at,
            used_at: None,
        });
        Ok(())
    }

    fn pending(
        &self,
        token: &ResetToken,
        now: DateTime<Utc>,
    ) -> Result<Option<Uuid>, StorageError> {
        self.check()?;
        Ok(self
            .entry_of(token)
            .filter(|entry| entry.used_at.is_none() && entry.expires_at > now)
            .map(|entry| entry.user_id))
    }

    fn consume(
        &self,
        token: &ResetToken,
        password_hash: &PasswordHash,
        notice_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Option<Uuid>, StorageError> {
        self.check()?;
        let mut entries = self.state.entries.lock().expect("entries lock");
        let Some(entry) = entries.iter_mut().find(|entry| {
            entry.token == token.expose() && entry.used_at.is_none() && entry.expires_at > now
        }) else {
            return Ok(None);
        };
        entry.used_at = Some(now);
        let user_id = entry.user_id;
        drop(entries);
        self.users.set_password_hash(user_id, password_hash, now);
        self.outbox
            .push(notice_id, EmailRequest::PasswordChanged { user_id }, now);
        Ok(Some(user_id))
    }
}

impl PasswordResetRepository for FakePasswordResetStore {
    fn issue(
        &self,
        user_id: Uuid,
        token: &ResetToken,
        issued_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.insert(user_id, token, issued_at, expires_at))
    }

    fn find_pending(
        &self,
        token: &ResetToken,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<Uuid>, StorageError>> + Send {
        std::future::ready(self.pending(token, now))
    }

    fn redeem(
        &self,
        token: &ResetToken,
        password_hash: &PasswordHash,
        notice_id: Uuid,
        now: DateTime<Utc>,
    ) -> impl Future<Output = Result<Option<Uuid>, StorageError>> + Send {
        std::future::ready(self.consume(token, password_hash, notice_id, now))
    }
}
