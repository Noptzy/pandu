use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_domain::area::ScoredArea;
use pandu_domain::ports::ScoreCache;

#[derive(Default)]
struct State {
    stored: Mutex<HashMap<Profile, Vec<ScoredArea>>>,
    get_failure: Mutex<Option<StorageError>>,
    put_failure: Mutex<Option<StorageError>>,
    gets: AtomicUsize,
    puts: AtomicUsize,
}

#[derive(Clone, Default)]
pub struct FakeScoreCache {
    state: Arc<State>,
}

impl FakeScoreCache {
    pub fn seed(&self, profile: Profile, areas: Vec<ScoredArea>) {
        self.state
            .stored
            .lock()
            .expect("stored lock")
            .insert(profile, areas);
    }

    pub fn fail_gets_with(&self, error: StorageError) {
        *self.state.get_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_puts_with(&self, error: StorageError) {
        *self.state.put_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn stored(&self, profile: Profile) -> Option<Vec<ScoredArea>> {
        self.state
            .stored
            .lock()
            .expect("stored lock")
            .get(&profile)
            .cloned()
    }

    #[must_use]
    pub fn get_calls(&self) -> usize {
        self.state.gets.load(Ordering::SeqCst)
    }

    #[must_use]
    pub fn put_calls(&self) -> usize {
        self.state.puts.load(Ordering::SeqCst)
    }
}

impl FakeScoreCache {
    fn read(&self, profile: Profile) -> Result<Option<Vec<ScoredArea>>, StorageError> {
        self.state.gets.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.state.get_failure.lock().expect("failure lock").clone() {
            return Err(error);
        }
        Ok(self.stored(profile))
    }

    fn write(&self, profile: Profile, areas: &[ScoredArea]) -> Result<(), StorageError> {
        self.state.puts.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.state.put_failure.lock().expect("failure lock").clone() {
            return Err(error);
        }
        self.seed(profile, areas.to_vec());
        Ok(())
    }
}

impl ScoreCache for FakeScoreCache {
    fn get(
        &self,
        profile: Profile,
    ) -> impl Future<Output = Result<Option<Vec<ScoredArea>>, StorageError>> + Send {
        std::future::ready(self.read(profile))
    }

    fn put(
        &self,
        profile: Profile,
        areas: &[ScoredArea],
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.write(profile, areas))
    }
}
