use std::fmt;
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

pub const SESSION_IDLE_TIMEOUT: TimeDelta = TimeDelta::minutes(30);
pub const SESSION_ABSOLUTE_TIMEOUT: TimeDelta = TimeDelta::hours(12);
pub const SESSION_TOUCH_INTERVAL: TimeDelta = TimeDelta::seconds(60);
pub const SESSION_TOKEN_LENGTH: usize = 43;

#[derive(Clone, PartialEq, Eq)]
pub struct SessionToken(String);

impl SessionToken {
    #[must_use]
    pub const fn new(raw: String) -> Self {
        Self(raw)
    }

    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let well_formed = raw.len() == SESSION_TOKEN_LENGTH
            && raw
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_');
        well_formed.then(|| Self(raw.to_owned()))
    }

    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for SessionToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SessionToken(***)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub user_id: Uuid,
    pub business_id: Uuid,
    pub issued_at: DateTime<Utc>,
    pub last_active_at: DateTime<Utc>,
}

impl Session {
    #[must_use]
    pub const fn start(user_id: Uuid, business_id: Uuid, now: DateTime<Utc>) -> Self {
        Self {
            user_id,
            business_id,
            issued_at: now,
            last_active_at: now,
        }
    }

    #[must_use]
    pub fn is_expired(&self, now: DateTime<Utc>) -> bool {
        now - self.issued_at >= SESSION_ABSOLUTE_TIMEOUT
            || now - self.last_active_at >= SESSION_IDLE_TIMEOUT
    }

    #[must_use]
    pub fn needs_touch(&self, now: DateTime<Utc>) -> bool {
        now - self.last_active_at >= SESSION_TOUCH_INTERVAL
    }

    #[must_use]
    pub const fn touched(self, now: DateTime<Utc>) -> Self {
        Self {
            last_active_at: now,
            ..self
        }
    }

    #[must_use]
    pub fn time_to_live(&self, now: DateTime<Utc>) -> Duration {
        let until_absolute_limit = SESSION_ABSOLUTE_TIMEOUT - (now - self.issued_at);
        SESSION_IDLE_TIMEOUT
            .min(until_absolute_limit)
            .to_std()
            .unwrap_or(Duration::ZERO)
    }
}
