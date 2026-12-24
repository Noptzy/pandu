use std::future::ready;
use std::sync::{Arc, Mutex};

use pandu_application::{ReadinessProbe, ServiceFuture};
use pandu_domain::StorageError;

#[derive(Clone, Default)]
pub struct FakeReadiness {
    is_ready: Arc<Mutex<bool>>,
}

impl FakeReadiness {
    pub fn become_ready(&self) {
        *self.is_ready.lock().expect("readiness lock") = true;
    }
}

impl ReadinessProbe for FakeReadiness {
    fn ready(&self) -> ServiceFuture<'_, (), StorageError> {
        let is_ready = *self.is_ready.lock().expect("readiness lock");
        Box::pin(ready(if is_ready {
            Ok(())
        } else {
            Err(StorageError::Unavailable)
        }))
    }
}
