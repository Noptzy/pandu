use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use pandu_domain::ports::{HashError, PasswordHasher};
use pandu_domain::user::{Password, PasswordHash};

#[derive(Default)]
struct State {
    failure: Mutex<Option<HashError>>,
    hashes: AtomicUsize,
    verifications: AtomicUsize,
    decoys: AtomicUsize,
}

#[derive(Clone, Default)]
pub struct FakePasswordHasher {
    state: Arc<State>,
}

impl FakePasswordHasher {
    #[must_use]
    pub fn hash_of(password: &str) -> PasswordHash {
        PasswordHash::new(format!("fake-hash:{password}")).expect("a non-empty hash")
    }

    pub fn fail_with(&self, error: HashError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn hash_calls(&self) -> usize {
        self.state.hashes.load(Ordering::SeqCst)
    }

    #[must_use]
    pub fn verify_calls(&self) -> usize {
        self.state.verifications.load(Ordering::SeqCst)
    }

    #[must_use]
    pub fn decoy_calls(&self) -> usize {
        self.state.decoys.load(Ordering::SeqCst)
    }

    fn failure(&self) -> Option<HashError> {
        *self.state.failure.lock().expect("failure lock")
    }

    fn hashed(&self, password: &Password) -> Result<PasswordHash, HashError> {
        self.state.hashes.fetch_add(1, Ordering::SeqCst);
        match self.failure() {
            Some(error) => Err(error),
            None => Ok(Self::hash_of(password.expose())),
        }
    }

    fn verified(
        &self,
        password: &Password,
        stored: Option<&PasswordHash>,
    ) -> Result<bool, HashError> {
        self.state.verifications.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.failure() {
            return Err(error);
        }
        if let Some(stored) = stored {
            return Ok(*stored == Self::hash_of(password.expose()));
        }
        self.state.decoys.fetch_add(1, Ordering::SeqCst);
        Ok(false)
    }
}

impl PasswordHasher for FakePasswordHasher {
    fn hash(
        &self,
        password: &Password,
    ) -> impl Future<Output = Result<PasswordHash, HashError>> + Send {
        std::future::ready(self.hashed(password))
    }

    fn verify_or_decoy(
        &self,
        password: &Password,
        stored: Option<&PasswordHash>,
    ) -> impl Future<Output = Result<bool, HashError>> + Send {
        std::future::ready(self.verified(password, stored))
    }
}
