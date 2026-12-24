use pandu_domain::ports::{Admission, RateLimit, RateLimiter};

use super::error::AuthError;
use super::security_log;

pub async fn admit(
    limiter: &impl RateLimiter,
    limit: &RateLimit,
    subject: &str,
) -> Result<(), AuthError> {
    match limiter.hit(limit, subject).await? {
        Admission::Allowed => Ok(()),
        Admission::Blocked { retry_after } => {
            security_log::rate_limited(limit.bucket);
            Err(AuthError::RateLimited { retry_after })
        }
    }
}
