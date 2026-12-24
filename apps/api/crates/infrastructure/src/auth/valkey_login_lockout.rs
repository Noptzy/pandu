use std::time::Duration;

use fred::prelude::{Client, KeysInterface, LuaInterface};
use pandu_domain::StorageError;
use pandu_domain::ports::{FailureCounts, LockScope, LoginLockout};
use pandu_domain::user::Email;

use super::lockout_keys::{
    account_failures_key, account_lock_key, client_failures_key, client_index_key, client_lock_key,
    digest_of, failures_prefix, lock_prefix,
};
use super::lockout_scripts::{CLEAR_ACCOUNT, COUNT_FAILURE, EXTEND_LOCK, FORGIVE_CLIENT};
use crate::cache::valkey_link::{bounded, millis};

#[derive(Clone)]
pub struct ValkeyLoginLockout {
    client: Client,
}

impl ValkeyLoginLockout {
    #[must_use]
    pub const fn new(client: Client) -> Self {
        Self { client }
    }

    async fn time_left(&self, key: String) -> Result<Option<Duration>, StorageError> {
        let left_millis: i64 = bounded(self.client.pttl(key)).await?;
        Ok(u64::try_from(left_millis)
            .ok()
            .filter(|left| *left > 0)
            .map(Duration::from_millis))
    }

    async fn run(
        &self,
        script: &str,
        keys: Vec<String>,
        arguments: Vec<String>,
    ) -> Result<(), StorageError> {
        bounded(self.client.eval::<i64, _, _, _>(script, keys, arguments))
            .await
            .map(|_| ())
    }
}

impl LoginLockout for ValkeyLoginLockout {
    async fn remaining(
        &self,
        email: &Email,
        client: &str,
    ) -> Result<Option<Duration>, StorageError> {
        let own = self.time_left(client_lock_key(email, client)).await?;
        let shared = self.time_left(account_lock_key(email)).await?;
        Ok(own.max(shared))
    }

    async fn record_failure(
        &self,
        email: &Email,
        client: &str,
        memory: Duration,
    ) -> Result<FailureCounts, StorageError> {
        let keys = vec![
            client_failures_key(email, client),
            account_failures_key(email),
            client_lock_key(email, client),
            account_lock_key(email),
            client_index_key(email),
        ];
        let arguments = vec![millis(memory).to_string(), digest_of(client)];
        let counts: Vec<i64> = bounded(self.client.eval(COUNT_FAILURE, keys, arguments)).await?;
        let count = |index: usize| {
            counts
                .get(index)
                .map_or(0, |value| u32::try_from(*value).unwrap_or(u32::MAX))
        };
        Ok(FailureCounts {
            client: count(0),
            account: count(1),
        })
    }

    async fn lock(
        &self,
        email: &Email,
        scope: LockScope<'_>,
        duration: Duration,
    ) -> Result<(), StorageError> {
        let key = match scope {
            LockScope::Client(client) => client_lock_key(email, client),
            LockScope::Account => account_lock_key(email),
        };
        self.run(EXTEND_LOCK, vec![key], vec![millis(duration).to_string()])
            .await
    }

    async fn forgive(&self, email: &Email, client: &str) -> Result<(), StorageError> {
        let keys = vec![
            client_failures_key(email, client),
            client_lock_key(email, client),
            client_index_key(email),
        ];
        self.run(FORGIVE_CLIENT, keys, vec![digest_of(client)])
            .await
    }

    async fn clear(&self, email: &Email) -> Result<(), StorageError> {
        let keys = vec![
            client_index_key(email),
            account_failures_key(email),
            account_lock_key(email),
        ];
        let prefixes = vec![failures_prefix(email), lock_prefix(email)];
        self.run(CLEAR_ACCOUNT, keys, prefixes).await
    }
}
