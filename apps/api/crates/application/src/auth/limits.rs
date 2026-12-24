use std::time::Duration;

use chrono::TimeDelta;

use pandu_domain::ports::RateLimit;

pub const LOGIN_PER_IP: RateLimit = RateLimit {
    bucket: "login-ip",
    max_hits: 30,
    window: Duration::from_mins(5),
};

pub const LOGIN_PER_EMAIL: RateLimit = RateLimit {
    bucket: "login-email",
    max_hits: 100,
    window: Duration::from_mins(5),
};

pub const REGISTER_PER_IP: RateLimit = RateLimit {
    bucket: "register-ip",
    max_hits: 30,
    window: Duration::from_hours(1),
};

pub const LOCKOUT_THRESHOLD: u32 = 5;
pub const LOCKOUT_DELAYS: [Duration; 3] = [
    Duration::from_mins(1),
    Duration::from_mins(5),
    Duration::from_mins(15),
];
pub const ACCOUNT_LOCKOUT_THRESHOLD: u32 = 50;
pub const ACCOUNT_LOCK: Duration = Duration::from_mins(15);
pub const FAILURE_MEMORY: Duration = Duration::from_hours(1);
pub const HASHING_BUSY_RETRY: Duration = Duration::from_secs(2);

#[must_use]
pub fn lock_duration(failures: u32) -> Option<Duration> {
    let beyond_threshold = failures.checked_sub(LOCKOUT_THRESHOLD)?;
    let step = usize::try_from(beyond_threshold).unwrap_or(usize::MAX);
    LOCKOUT_DELAYS
        .get(step)
        .or_else(|| LOCKOUT_DELAYS.last())
        .copied()
}

pub const FORGOT_PER_IP: RateLimit = RateLimit {
    bucket: "forgot-ip",
    max_hits: 10,
    window: Duration::from_hours(1),
};

pub const FORGOT_PER_EMAIL: RateLimit = RateLimit {
    bucket: "forgot-email",
    max_hits: 5,
    window: Duration::from_hours(1),
};

pub const RESET_PER_IP: RateLimit = RateLimit {
    bucket: "reset-ip",
    max_hits: 20,
    window: Duration::from_hours(1),
};

pub const RESET_TOKEN_LIFETIME: TimeDelta = TimeDelta::minutes(30);
