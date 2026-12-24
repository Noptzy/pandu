use std::time::Duration;

use pandu_domain::ports::RateLimit;

const WINDOW: Duration = Duration::from_mins(5);

pub const HISTORY_TURNS: u64 = 6;
pub const MESSAGE_MAX_CHARS: usize = 500;

pub const VISITOR_LIMIT: RateLimit = RateLimit {
    bucket: "assistant-ip",
    max_hits: 10,
    window: WINDOW,
};

pub const OWNER_LIMIT: RateLimit = RateLimit {
    bucket: "assistant-business",
    max_hits: 30,
    window: WINDOW,
};
