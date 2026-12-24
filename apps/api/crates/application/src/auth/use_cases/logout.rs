use pandu_domain::session::{SessionStore, SessionToken};

use crate::auth::error::AuthError;
use crate::auth::security_log;

pub struct LogoutUseCase<S> {
    sessions: S,
}

impl<S: SessionStore> LogoutUseCase<S> {
    pub const fn new(sessions: S) -> Self {
        Self { sessions }
    }

    pub async fn execute(&self, token: Option<&SessionToken>) -> Result<(), AuthError> {
        let Some(token) = token else {
            return Ok(());
        };
        let session = self.sessions.find(token).await?;
        self.sessions.revoke(token).await?;
        if let Some(session) = session {
            security_log::logged_out(session.user_id);
        }
        Ok(())
    }
}
