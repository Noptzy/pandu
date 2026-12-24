use std::time::Duration;

use chrono::{DateTime, Utc};
use pandu_domain::StorageError;
use pandu_domain::session::{Session, SessionStore, SessionToken};
use uuid::Uuid;

use super::session_keys::token_digest;
use super::valkey_session_cache::{CachedSession, ValkeySessionCache};
use crate::db::repository::SeaOrmSessionRepository;

#[derive(Clone)]
pub struct CachedSessionStore {
    sessions: SeaOrmSessionRepository,
    cache: ValkeySessionCache,
}

impl CachedSessionStore {
    #[must_use]
    pub const fn new(sessions: SeaOrmSessionRepository, cache: ValkeySessionCache) -> Self {
        Self { sessions, cache }
    }

    async fn revoke_digests(&self, digests: Vec<String>) -> Result<(), StorageError> {
        self.cache.mark_revoked(&digests).await?;
        self.sessions.delete(digests).await
    }
}

fn tolerate(outcome: Result<(), StorageError>) {
    if let Err(error) = outcome {
        tracing::warn!(%error, "sesi belum tersalin ke cache");
    }
}

impl SessionStore for CachedSessionStore {
    async fn create(
        &self,
        token: &SessionToken,
        session: &Session,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        let digest = token_digest(token);
        self.sessions
            .delete_expired(session.user_id, session.issued_at)
            .await?;
        self.sessions.insert(&digest, session).await?;
        tolerate(self.cache.fill(&digest, session, time_to_live).await);
        Ok(())
    }

    async fn find(&self, token: &SessionToken) -> Result<Option<Session>, StorageError> {
        let digest = token_digest(token);
        match self.cache.read(&digest).await {
            Ok(CachedSession::Live(session)) => return Ok(Some(session)),
            Ok(CachedSession::Revoked) => return Ok(None),
            Ok(CachedSession::Unknown) | Err(_) => {}
        }
        let found = self.sessions.find(&digest).await?;
        if let Some(session) = &found {
            let time_to_live = session.time_to_live(session.last_active_at);
            tolerate(self.cache.fill(&digest, session, time_to_live).await);
        }
        Ok(found)
    }

    async fn touch(
        &self,
        token: &SessionToken,
        active_at: DateTime<Utc>,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        let digest = token_digest(token);
        self.sessions.touch(&digest, active_at).await?;
        if let Some(session) = self.sessions.find(&digest).await? {
            tolerate(self.cache.refresh(&digest, &session, time_to_live).await);
        }
        Ok(())
    }

    async fn revoke(&self, token: &SessionToken) -> Result<(), StorageError> {
        let digest = token_digest(token);
        let is_cached = matches!(self.cache.read(&digest).await, Ok(CachedSession::Live(_)));
        if !is_cached && self.sessions.find(&digest).await?.is_none() {
            return Ok(());
        }
        self.revoke_digests(vec![digest]).await
    }

    async fn revoke_all(&self, user_id: Uuid) -> Result<(), StorageError> {
        let digests = self.sessions.hashes_of(user_id).await?;
        self.revoke_digests(digests).await
    }
}
