use tracing_subscriber::EnvFilter;

use crate::config::env::DEFAULT_LOG_FILTER;

#[must_use]
pub fn filter(directives: &str) -> EnvFilter {
    EnvFilter::try_new(directives).unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER))
}

pub fn init(directives: &str) {
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_env_filter(filter(directives))
        .init();
}
