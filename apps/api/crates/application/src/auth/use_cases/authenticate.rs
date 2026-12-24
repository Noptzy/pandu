use chrono::{DateTime, Utc};
use pandu_domain::ports::Clock;
use pandu_domain::session::{Session, SessionStore, SessionToken};
use pandu_domain::user::UserRepository;

use crate::auth::error::AuthError;
use crate::auth::owner::AuthenticatedOwner;

pub struct AuthenticateUseCase<U, S, C> {
    users: U,
    sessions: S,
    clock: C,
}

impl<U: UserRepository, S: SessionStore, C: Clock> AuthenticateUseCase<U, S, C> {
    pub const fn new(users: U, sessions: S, clock: C) -> Self {
        Self {
            users,
            sessions,
            clock,
        }
    }

    pub async fn execute(&self, token: &SessionToken) -> Result<AuthenticatedOwner, AuthError> {
        let now = self.clock.now();
        let session = self.live_session(token, now).await?;
        if session.needs_touch(now) {
            let touched = session.touched(now);
            self.sessions
                .touch(token, touched.last_active_at, touched.time_to_live(now))
                .await?;
        }
        Ok(owner_of(&session))
    }

    pub async fn peek(&self, token: &SessionToken) -> Result<AuthenticatedOwner, AuthError> {
        let session = self.live_session(token, self.clock.now()).await?;
        Ok(owner_of(&session))
    }

    async fn live_session(
        &self,
        token: &SessionToken,
        now: DateTime<Utc>,
    ) -> Result<Session, AuthError> {
        let session = self
            .sessions
            .find(token)
            .await?
            .ok_or(AuthError::Unauthenticated)?;
        if session.is_expired(now) || !self.account_exists(&session).await? {
            self.sessions.revoke(token).await?;
            return Err(AuthError::Unauthenticated);
        }
        Ok(session)
    }

    async fn account_exists(&self, session: &Session) -> Result<bool, AuthError> {
        let account = self.users.find_by_id(session.user_id).await?;
        Ok(account.is_some())
    }
}

const fn owner_of(session: &Session) -> AuthenticatedOwner {
    AuthenticatedOwner {
        user_id: session.user_id,
        business_id: session.business_id,
    }
}
