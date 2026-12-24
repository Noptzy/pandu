use std::time::Duration;

use fred::prelude::{Client, Expiration, KeysInterface, LuaInterface, SetOptions};
use pandu_domain::StorageError;
use pandu_domain::session::Session;

use super::session_codec::{decode, encode};
use super::session_keys::session_key;
use super::valkey_scripts::{REFRESH_SESSION, REVOKE_SESSIONS, REVOKED};
use crate::cache::valkey_link::{bounded, millis};

pub const SESSION_CACHE_LIFETIME: Duration = Duration::from_mins(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CachedSession {
    Unknown,
    Revoked,
    Live(Session),
}

#[derive(Clone)]
pub struct ValkeySessionCache {
    client: Client,
}

impl ValkeySessionCache {
    #[must_use]
    pub const fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn read(&self, digest: &str) -> Result<CachedSession, StorageError> {
        let stored: Option<String> = bounded(self.client.get(session_key(digest))).await?;
        match stored.as_deref() {
            None => Ok(CachedSession::Unknown),
            Some(REVOKED) => Ok(CachedSession::Revoked),
            Some(payload) => decode(payload).map(CachedSession::Live),
        }
    }

    pub async fn fill(
        &self,
        digest: &str,
        session: &Session,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        bounded(self.client.set::<(), _, _>(
            session_key(digest),
            encode(session)?,
            Some(Expiration::PX(cache_millis(time_to_live))),
            Some(SetOptions::NX),
            false,
        ))
        .await
    }

    pub async fn refresh(
        &self,
        digest: &str,
        session: &Session,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        let arguments = vec![
            encode(session)?,
            cache_millis(time_to_live).to_string(),
            REVOKED.to_owned(),
        ];
        bounded(self.client.eval::<i64, _, _, _>(
            REFRESH_SESSION,
            vec![session_key(digest)],
            arguments,
        ))
        .await
        .map(|_| ())
    }

    pub async fn mark_revoked(&self, digests: &[String]) -> Result<(), StorageError> {
        if digests.is_empty() {
            return Ok(());
        }
        let keys: Vec<String> = digests.iter().map(|digest| session_key(digest)).collect();
        let arguments = vec![
            REVOKED.to_owned(),
            millis(SESSION_CACHE_LIFETIME).to_string(),
        ];
        bounded(
            self.client
                .eval::<i64, _, _, _>(REVOKE_SESSIONS, keys, arguments),
        )
        .await
        .map(|_| ())
    }
}

fn cache_millis(time_to_live: Duration) -> i64 {
    millis(time_to_live.min(SESSION_CACHE_LIFETIME))
}
