use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};

#[derive(Default)]
struct State {
    sent: Mutex<Vec<EmailMessage>>,
    next_failure: Mutex<Option<EmailError>>,
    standing_failure: Mutex<Option<EmailError>>,
    attempts: AtomicUsize,
}

#[derive(Clone, Default)]
pub struct FakeEmailSender {
    state: Arc<State>,
}

impl FakeEmailSender {
    pub fn fail_next_with(&self, error: EmailError) {
        *self.state.next_failure.lock().expect("failure lock") = Some(error);
    }

    pub fn fail_always_with(&self, error: EmailError) {
        *self.state.standing_failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn sent(&self) -> Vec<EmailMessage> {
        self.state.sent.lock().expect("sent lock").clone()
    }

    #[must_use]
    pub fn attempts(&self) -> usize {
        self.state.attempts.load(Ordering::SeqCst)
    }

    fn deliver(&self, message: &EmailMessage) -> Result<(), EmailError> {
        let outcome = self.failure();
        self.state.attempts.fetch_add(1, Ordering::SeqCst);
        if outcome.is_none() {
            self.state
                .sent
                .lock()
                .expect("sent lock")
                .push(message.clone());
        }
        outcome.map_or(Ok(()), Err)
    }

    fn failure(&self) -> Option<EmailError> {
        let next = self.state.next_failure.lock().expect("failure lock").take();
        next.or(*self.state.standing_failure.lock().expect("failure lock"))
    }
}

impl EmailSender for FakeEmailSender {
    fn send(&self, message: &EmailMessage) -> impl Future<Output = Result<(), EmailError>> + Send {
        std::future::ready(self.deliver(message))
    }
}
