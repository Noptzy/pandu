use std::sync::Arc;
use std::thread::available_parallelism;
use std::time::Duration;

use pandu_domain::ports::HashError;
use tokio::sync::Semaphore;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

pub const SLOT_WAIT: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub struct HashingLimiter {
    slots: Arc<Semaphore>,
    wait: Duration,
}

#[must_use]
pub fn default_slots() -> usize {
    available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .saturating_sub(1)
        .max(1)
}

impl HashingLimiter {
    #[must_use]
    pub fn new(slots: usize, wait: Duration) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(slots.max(1))),
            wait,
        }
    }

    pub async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, HashError> {
        let permit = timeout(self.wait, Arc::clone(&self.slots).acquire_owned())
            .await
            .map_err(|_| HashError::Saturated)?
            .map_err(|_| HashError::Failed)?;
        spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(|_| HashError::Failed)
    }
}
