use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use pandu_domain::StorageError;
use pandu_domain::area::{MapPointRepository, MapPoints};

#[derive(Default)]
struct State {
    points: Mutex<Option<MapPoints>>,
    next_failure: Mutex<Option<StorageError>>,
    calls: AtomicUsize,
}

#[derive(Clone, Default)]
pub struct FakeMapPointRepository {
    state: Arc<State>,
}

impl FakeMapPointRepository {
    #[must_use]
    pub fn with_points(self, points: MapPoints) -> Self {
        self.replace_points(points);
        self
    }

    pub fn replace_points(&self, points: MapPoints) {
        *self.state.points.lock().expect("points lock") = Some(points);
    }

    pub fn fail_next_with(&self, error: StorageError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn list_calls(&self) -> usize {
        self.state.calls.load(Ordering::SeqCst)
    }

    fn respond(&self) -> Result<MapPoints, StorageError> {
        self.state.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.state.next_failure.lock().expect("failure lock").take() {
            return Err(error);
        }
        let points = self.state.points.lock().expect("points lock");
        Ok(points.clone().unwrap_or(MapPoints {
            fnb_points: Vec::new(),
            crowd_pullers: Vec::new(),
        }))
    }
}

impl MapPointRepository for FakeMapPointRepository {
    fn list(&self) -> impl Future<Output = Result<MapPoints, StorageError>> + Send {
        std::future::ready(self.respond())
    }
}
