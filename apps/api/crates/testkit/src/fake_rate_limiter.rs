use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pandu_domain::StorageError;
use pandu_domain::ports::{Admission, RateLimit, RateLimiter};

#[derive(Default)]
struct State {
    hits: Mutex<HashMap<(String, String), u32>>,
    forced: Mutex<HashMap<String, Duration>>,
    failure: Mutex<Option<StorageError>>,
}

#[derive(Clone, Default)]
pub struct FakeRateLimiter {
    state: Arc<State>,
}

impl FakeRateLimiter {
    pub fn force_block(&self, bucket: &str, retry_after: Duration) {
        self.state
            .forced
            .lock()
            .expect("forced lock")
            .insert(bucket.to_owned(), retry_after);
    }

    pub fn fail_with(&self, error: StorageError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn hits(&self, bucket: &str, subject: &str) -> u32 {
        self.state
            .hits
            .lock()
            .expect("hits lock")
            .get(&(bucket.to_owned(), subject.to_owned()))
            .copied()
            .unwrap_or(0)
    }

    fn admit(&self, limit: &RateLimit, subject: &str) -> Result<Admission, StorageError> {
        if let Some(error) = self.state.failure.lock().expect("failure lock").clone() {
            return Err(error);
        }
        let mut hits = self.state.hits.lock().expect("hits lock");
        let count = hits
            .entry((limit.bucket.to_owned(), subject.to_owned()))
            .or_insert(0);
        *count += 1;
        let forced = self
            .state
            .forced
            .lock()
            .expect("forced lock")
            .get(limit.bucket)
            .copied();
        Ok(match forced {
            Some(retry_after) => Admission::Blocked { retry_after },
            None if *count > limit.max_hits => Admission::Blocked {
                retry_after: limit.window,
            },
            None => Admission::Allowed,
        })
    }
}

impl RateLimiter for FakeRateLimiter {
    fn hit(
        &self,
        limit: &RateLimit,
        subject: &str,
    ) -> impl Future<Output = Result<Admission, StorageError>> + Send {
        std::future::ready(self.admit(limit, subject))
    }
}
