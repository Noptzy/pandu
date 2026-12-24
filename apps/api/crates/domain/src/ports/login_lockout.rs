use std::time::Duration;

use crate::StorageError;
use crate::user::Email;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockScope<'a> {
    Client(&'a str),
    Account,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FailureCounts {
    pub client: u32,
    pub account: u32,
}

pub trait LoginLockout: Send + Sync {
    fn remaining(
        &self,
        email: &Email,
        client: &str,
    ) -> impl Future<Output = Result<Option<Duration>, StorageError>> + Send;

    fn record_failure(
        &self,
        email: &Email,
        client: &str,
        memory: Duration,
    ) -> impl Future<Output = Result<FailureCounts, StorageError>> + Send;

    fn lock(
        &self,
        email: &Email,
        scope: LockScope<'_>,
        duration: Duration,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn forgive(
        &self,
        email: &Email,
        client: &str,
    ) -> impl Future<Output = Result<(), StorageError>> + Send;

    fn clear(&self, email: &Email) -> impl Future<Output = Result<(), StorageError>> + Send;
}
