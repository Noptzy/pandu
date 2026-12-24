use std::time::Duration;

use fred::prelude::{Client, LuaInterface};
use pandu_domain::StorageError;
use pandu_domain::ports::{Admission, RateLimit, RateLimiter};
use uuid::Uuid;

use super::digest::sha256_hex;
use super::valkey_scripts::SLIDING_WINDOW;
use crate::cache::valkey_link::{bounded, millis};

#[derive(Clone)]
pub struct ValkeyRateLimiter {
    client: Client,
}

#[must_use]
pub fn rate_key(limit: &RateLimit, subject: &str) -> String {
    format!("pandu:rate:v1:{}:{}", limit.bucket, sha256_hex(subject))
}

impl ValkeyRateLimiter {
    #[must_use]
    pub const fn new(client: Client) -> Self {
        Self { client }
    }
}

impl RateLimiter for ValkeyRateLimiter {
    async fn hit(&self, limit: &RateLimit, subject: &str) -> Result<Admission, StorageError> {
        let arguments = vec![
            millis(limit.window).to_string(),
            limit.max_hits.to_string(),
            Uuid::new_v4().to_string(),
        ];
        let wait_millis: i64 = bounded(self.client.eval(
            SLIDING_WINDOW,
            vec![rate_key(limit, subject)],
            arguments,
        ))
        .await?;
        Ok(match u64::try_from(wait_millis) {
            Ok(wait) if wait > 0 => Admission::Blocked {
                retry_after: Duration::from_millis(wait),
            },
            _ => Admission::Allowed,
        })
    }
}
