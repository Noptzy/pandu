use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    num::{NonZeroU32, NonZeroUsize},
};

use super::{
    env_source::ProcessEnv, error::ConfigError, secret::Secret, validate_env::validate_env,
};

pub const DEFAULT_API_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);
pub const DEFAULT_LOG_FILTER: &str = "info";
pub const DEFAULT_GEMINI_MODELS: [&str; 3] =
    ["gemini-4-hydrogen", "gemini-3.8-flash", "gemini-3.6-flash"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub api_addr: SocketAddr,
    pub database_url: Secret,
    pub database_max_connections: Option<NonZeroU32>,
    pub valkey_url: Secret,
    pub public_origin: String,
    pub expose_docs: bool,
    pub cookie_secure: bool,
    pub hashing_slots: Option<NonZeroUsize>,
    pub gemini_api_key: Option<Secret>,
    pub gemini_models: Vec<String>,
    pub log_filter: String,
}

impl AppConfig {
    pub fn from_process_env() -> Result<Self, ConfigError> {
        validate_env(&ProcessEnv)
    }
}
