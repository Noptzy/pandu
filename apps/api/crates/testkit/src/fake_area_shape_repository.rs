use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use pandu_domain::StorageError;
use pandu_domain::area::{AreaShape, AreaShapeRepository};

#[derive(Default)]
struct State {
    shapes: Mutex<Vec<AreaShape>>,
    next_failure: Mutex<Option<StorageError>>,
    calls: AtomicUsize,
}

#[derive(Clone, Default)]
pub struct FakeAreaShapeRepository {
    state: Arc<State>,
}

impl FakeAreaShapeRepository {
    #[must_use]
    pub fn with_shapes(self, shapes: Vec<AreaShape>) -> Self {
        *self.state.shapes.lock().expect("shapes lock") = shapes;
        self
    }

    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn list_calls(&self) -> usize {
        self.state.calls.load(Ordering::SeqCst)
    }

    fn respond(&self) -> Result<Vec<AreaShape>, StorageError> {
        self.state.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.state.next_failure.lock().expect("failure lock").take() {
            return Err(error);
        }
        Ok(self.state.shapes.lock().expect("shapes lock").clone())
    }
}

impl AreaShapeRepository for FakeAreaShapeRepository {
    fn list(&self) -> impl Future<Output = Result<Vec<AreaShape>, StorageError>> + Send {
        std::future::ready(self.respond())
    }
}
