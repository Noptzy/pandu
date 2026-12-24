use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::session::{Session, SessionStore, SessionToken};
use uuid::Uuid;

#[derive(Default)]
struct State {
    sessions: Mutex<HashMap<String, (Session, Duration)>>,
    failure: Mutex<Option<StorageError>>,
    touches: Mutex<Vec<Duration>>,
}

#[derive(Clone, Default)]
pub struct FakeSessionStore {
    state: Arc<State>,
}

impl FakeSessionStore {
    pub fn seed(&self, token: &SessionToken, session: Session, time_to_live: Duration) {
        self.state
            .sessions
            .lock()
            .expect("sessions lock")
            .insert(token.expose().to_owned(), (session, time_to_live));
    }

    pub fn fail_with(&self, error: StorageError) {
        *self.state.failure.lock().expect("failure lock") = Some(error);
    }

    #[must_use]
    pub fn get(&self, token: &SessionToken) -> Option<(Session, Duration)> {
        self.state
            .sessions
            .lock()
            .expect("sessions lock")
            .get(token.expose())
            .copied()
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.state.sessions.lock().expect("sessions lock").len()
    }

    #[must_use]
    pub fn touch_lifetimes(&self) -> Vec<Duration> {
        self.state.touches.lock().expect("touches lock").clone()
    }

    fn check(&self) -> Result<(), StorageError> {
        match self.state.failure.lock().expect("failure lock").clone() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn insert(
        &self,
        token: &SessionToken,
        session: &Session,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        self.check()?;
        self.seed(token, *session, time_to_live);
        Ok(())
    }

    fn read(&self, token: &SessionToken) -> Result<Option<Session>, StorageError> {
        self.check()?;
        Ok(self.get(token).map(|(session, _)| session))
    }

    fn renew(
        &self,
        token: &SessionToken,
        active_at: DateTime<Utc>,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        self.check()?;
        self.state
            .touches
            .lock()
            .expect("touches lock")
            .push(time_to_live);
        if let Some((session, _)) = self.get(token) {
            self.seed(token, session.touched(active_at), time_to_live);
        }
        Ok(())
    }

    fn remove(&self, token: &SessionToken) -> Result<(), StorageError> {
        self.check()?;
        self.state
            .sessions
            .lock()
            .expect("sessions lock")
            .remove(token.expose());
        Ok(())
    }

    fn remove_all(&self, user_id: Uuid) -> Result<(), StorageError> {
        self.check()?;
        self.state
            .sessions
            .lock()
            .expect("sessions lock")
            .retain(|_, (session, _)| session.user_id != user_id);
        Ok(())
    }
}

impl SessionStore for FakeSessionStore {
    fn create(
        &self,
        token: &SessionToken,
        session: &Session,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.insert(token, session, time_to_live))
    }

    fn find(
        &self,
        token: &SessionToken,
    ) -> impl Future<Output = Result<Option<Session>, StorageError>> + Send {
        std::future::ready(self.read(token))
    }

    fn touch(
        &self,
        token: &SessionToken,
        active_at: DateTime<Utc>,
        time_to_live: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.renew(token, active_at, time_to_live))
    }

    fn revoke(
        &self,
        token: &SessionToken,
    ) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.remove(token))
    }

    fn revoke_all(&self, user_id: Uuid) -> impl Future<Output = Result<(), StorageError>> + Send {
        std::future::ready(self.remove_all(user_id))
    }
}
