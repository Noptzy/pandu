use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pandu_domain::StorageError;
use pandu_domain::ports::{FailureCounts, LockScope, LoginLockout};
use pandu_domain::user::Email;

type Key = (String, Option<String>);

#[derive(Default)]
struct State {
    failures: Mutex<HashMap<Key, u32>>,
    locks: Mutex<HashMap<Key, Duration>>,
    failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeLoginLockout {
    state: Arc<State>,
}

fn pair(email: &Email, client: &str) -> Key {
    (email.normalized().to_owned(), Some(client.to_owned()))
}

fn account(email: &Email) -> Key {
    (email.normalized().to_owned(), None)
}

impl FakeLoginLockout {
    pub fn fail_with(&self, error: StorageError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    pub fn expire_lock(&self, email: &Email) {
        self.state
            .locks
            .lock()
            .expect("locks lock")
            .retain(|(owner, _), _| owner != email.normalized());
    }

    #[must_use]
    pub fn failures(&self, email: &Email) -> u32 {
        self.state
            .failures
            .lock()
            .expect("failures lock")
            .iter()
            .filter(|((owner, client), _)| owner == email.normalized() && client.is_some())
            .map(|(_, count)| count)
            .sum()
    }

    #[must_use]
    pub fn account_failures(&self, email: &Email) -> u32 {
        self.state
            .failures
            .lock()
            .expect("failures lock")
            .get(&account(email))
            .copied()
            .unwrap_or(0)
    }

    #[must_use]
    pub fn locked_for(&self, email: &Email) -> Option<Duration> {
        self.state
            .locks
            .lock()
            .expect("locks lock")
            .iter()
            .filter(|((owner, _), _)| owner == email.normalized())
            .map(|(_, duration)| *duration)
            .max()
    }

    fn check(&self) -> Result<(), StorageError> {
        match self.state.failure.lock().expect("failure lock").clone() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn longest(&self, email: &Email, client: &str) -> Result<Option<Duration>, StorageError> {
        self.check()?;
        let locks = self.state.locks.lock().expect("locks lock");
        Ok([pair(email, client), account(email)]
            .iter()
            .filter_map(|key| locks.get(key).copied())
            .max())
    }

    fn count(&self, email: &Email, client: &str) -> Result<FailureCounts, StorageError> {
        if self.longest(email, client)?.is_some() {
            return Ok(FailureCounts::default());
        }
        let mut failures = self.state.failures.lock().expect("failures lock");
        let mut bump = |key: Key| {
            let total = failures.entry(key).or_insert(0);
            *total += 1;
            *total
        };
        Ok(FailureCounts {
            client: bump(pair(email, client)),
            account: bump(account(email)),
        })
    }

    fn store_lock(
        &self,
        email: &Email,
        scope: LockScope<'_>,
        duration: Duration,
    ) -> Result<(), StorageError> {
        self.check()?;
        let key = match scope {
            LockScope::Client(client) => pair(email, client),
            LockScope::Account => account(email),
        };
        let mut locks = self.state.locks.lock().expect("locks lock");
        let current = locks.entry(key).or_insert(duration);
        *current = (*current).max(duration);
        Ok(())
    }

    fn forget_pair(&self, email: &Email, client: &str) -> Result<(), StorageError> {
        self.check()?;
        let key = pair(email, client);
        self.state
            .failures
            .lock()
            .expect("failures lock")
            .remove(&key);
        self.state.locks.lock().expect("locks lock").remove(&key);
        Ok(())
    }

    fn forget(&self, email: &Email) -> Result<(), StorageError> {
        self.check()?;
        self.state
            .failures
            .lock()
            .expect("failures lock")
            .retain(|(owner, _), _| owner != email.normalized());
        self.expire_lock(email);
        Ok(())
    }
}

impl LoginLockout for FakeLoginLockout {
    fn remaining(
        &self,
        email: &Email,
        client: &str,
    ) -> impl Future<Output = Result<Option<Duration>, StorageError>> + Send {
        std::future::ready(self.longest(email, client))
    }

    fn record_failure(
        &self,
        email: &Email,
        client: &str,
        _memory: Duration,
    ) -> impl Future<Output = Result<FailureCounts, StorageError>> + Send {
        std::future::ready(self.count(email, client))
    }

    fn lock(
        &self,
        email: &Email,
        scope: LockScope<'_>,
        duration: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.store_lock(email, scope, duration))
    }

    fn forgive(
        &self,
        email: &Email,
        client: &str,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.forget_pair(email, client))
    }

    fn clear(&self, email: &Email) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.forget(email))
    }
}
