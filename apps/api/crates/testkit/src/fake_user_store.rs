use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::business::BusinessWriteError;
use pandu_domain::user::{Account, RegisterError, UserRepository};
use pandu_domain::user::{Email, PasswordHash};
use uuid::Uuid;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) accounts: Mutex<Vec<Account>>,
    pub(crate) known_areas: Mutex<Option<Vec<u16>>>,
    pub(crate) register_failure: Mutex<Option<RegisterError>>,
    pub(crate) read_failure: Mutex<Option<StorageError>>,
    pub(crate) update_failure: Mutex<Option<BusinessWriteError>>,
    pub(crate) delete_failure: Mutex<Option<BusinessWriteError>>,
    pub(crate) register_calls: AtomicUsize,
}

#[derive(Clone, Default)]
pub struct FakeUserStore {
    pub(crate) state: Arc<State>,
}

impl FakeUserStore {
    #[must_use]
    pub fn with_account(self, account: Account) -> Self {
        self.state
            .accounts
            .lock()
            .expect("accounts lock")
            .push(account);
        self
    }

    #[must_use]
    pub fn with_known_areas(self, areas: Vec<u16>) -> Self {
        *self.state.known_areas.lock().expect("areas lock") = Some(areas);
        self
    }

    pub fn fail_next_register_with(&self, error: RegisterError) {
        *self.state.register_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_next_read_with(&self, error: StorageError) {
        *self.state.read_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_next_update_with(&self, error: BusinessWriteError) {
        *self.state.update_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_next_delete_with(&self, error: BusinessWriteError) {
        *self.state.delete_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn set_password_hash(
        &self,
        user_id: Uuid,
        password_hash: &PasswordHash,
        at: DateTime<Utc>,
    ) {
        let mut accounts = self.state.accounts.lock().expect("accounts lock");
        if let Some(stored) = accounts
            .iter_mut()
            .find(|account| account.user.id() == user_id)
        {
            stored.user.change_password_hash(password_hash.clone(), at);
        }
    }

    #[must_use]
    pub fn accounts(&self) -> Vec<Account> {
        self.state.accounts.lock().expect("accounts lock").clone()
    }

    #[must_use]
    pub fn register_calls(&self) -> usize {
        self.state.register_calls.load(Ordering::SeqCst)
    }

    pub(crate) fn take_read_failure(&self) -> Result<(), StorageError> {
        match self.state.read_failure.lock().expect("failure lock").take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn insert(&self, account: &Account) -> Result<(), RegisterError> {
        self.state.register_calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self
            .state
            .register_failure
            .lock()
            .expect("failure lock")
            .take()
        {
            return Err(error);
        }
        let mut accounts = self.state.accounts.lock().expect("accounts lock");
        if accounts
            .iter()
            .any(|stored| stored.user.email() == account.user.email())
        {
            return Err(RegisterError::EmailTaken);
        }
        accounts.push(account.clone());
        Ok(())
    }

    fn discard(&self, user_id: Uuid) -> Result<(), StorageError> {
        self.take_read_failure()?;
        self.state
            .accounts
            .lock()
            .expect("accounts lock")
            .retain(|account| account.user.id() != user_id);
        Ok(())
    }

    fn by_email(&self, email: &Email) -> Result<Option<Account>, StorageError> {
        self.take_read_failure()?;
        Ok(self
            .accounts()
            .into_iter()
            .find(|account| account.user.email() == email))
    }

    pub(crate) fn by_id(&self, user_id: Uuid) -> Result<Option<Account>, StorageError> {
        self.take_read_failure()?;
        Ok(self
            .accounts()
            .into_iter()
            .find(|account| account.user.id() == user_id))
    }
}

impl UserRepository for FakeUserStore {
    fn register(
        &self,
        account: &Account,
    ) -> impl Future<Output = Result<(), RegisterError>> + Send {
        std::future::ready(self.insert(account))
    }

    fn remove(&self, user_id: Uuid) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.discard(user_id))
    }

    fn find_by_email(
        &self,
        email: &Email,
    ) -> impl Future<Output = Result<Option<Account>, StorageError>> + Send {
        std::future::ready(self.by_email(email))
    }

    fn find_by_id(
        &self,
        user_id: Uuid,
    ) -> impl Future<Output = Result<Option<Account>, StorageError>> + Send {
        std::future::ready(self.by_id(user_id))
    }
}
