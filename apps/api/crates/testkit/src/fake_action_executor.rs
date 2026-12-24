use std::collections::VecDeque;
use std::future::ready;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use pandu_application::approval::{ActionExecutor, ActionFailure};
use pandu_domain::approval::{ActionSummary, Actor, ApprovalAction, Detail};
use uuid::Uuid;

use crate::fake_unit::FakeUnit;

#[derive(Default)]
struct State {
    attempts: AtomicUsize,
    committed: Mutex<Vec<ApprovalAction>>,
    failures: Mutex<VecDeque<ActionFailure>>,
}

#[derive(Clone, Default)]
pub struct FakeActionExecutor {
    state: Arc<State>,
}

impl FakeActionExecutor {
    pub fn fail_next_with(&self, failure: ActionFailure) {
        let mut failures = self.state.failures.lock().expect("failure lock");
        failures.push_back(failure);
    }

    #[must_use]
    pub fn attempts(&self) -> usize {
        self.state.attempts.load(Ordering::SeqCst)
    }

    #[must_use]
    pub fn committed(&self) -> Vec<ApprovalAction> {
        self.state.committed.lock().expect("committed lock").clone()
    }

    fn summary(&self, action: &ApprovalAction) -> Result<ActionSummary, ActionFailure> {
        if let Some(failure) = self.next_failure() {
            return Err(failure);
        }
        Ok(ActionSummary {
            title: format!("Judul {}", action.kind().as_str()),
            description: "Keterangan".to_owned(),
            details: vec![Detail::new("Label", "Nilai")],
        })
    }

    fn next_failure(&self) -> Option<ActionFailure> {
        self.state
            .failures
            .lock()
            .expect("failure lock")
            .pop_front()
    }
}

impl ActionExecutor<FakeUnit> for FakeActionExecutor {
    fn describe(
        &self,
        _business_id: Uuid,
        action: &ApprovalAction,
    ) -> impl Future<Output = Result<ActionSummary, ActionFailure>> + Send {
        ready(self.summary(action))
    }

    async fn execute(
        &self,
        unit: &mut FakeUnit,
        _actor: Actor,
        action: &ApprovalAction,
    ) -> Result<(), ActionFailure> {
        self.state.attempts.fetch_add(1, Ordering::SeqCst);
        tokio::task::yield_now().await;
        if let Some(failure) = self.next_failure() {
            return Err(failure);
        }
        let state = Arc::clone(&self.state);
        let action = action.clone();
        unit.on_commit(move || {
            state.committed.lock().expect("committed lock").push(action);
        });
        Ok(())
    }
}
