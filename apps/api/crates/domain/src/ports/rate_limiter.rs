use std::time::Duration;

use crate::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimit {
    pub bucket: &'static str,
    pub max_hits: u32,
    pub window: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    Allowed,
    Blocked { retry_after: Duration },
}

pub trait RateLimiter: Send + Sync {
    fn hit(
        &self,
        limit: &RateLimit,
        subject: &str,
    ) -> impl Future<Output = Result<Admission, StorageError>> + Send;
}
