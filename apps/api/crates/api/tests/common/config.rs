use std::net::SocketAddr;

use pandu_infrastructure::config::{AppConfig, Secret};

pub fn config(database_url: &str, valkey_url: &str) -> AppConfig {
    AppConfig {
        api_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
        database_url: Secret::new(database_url),
        database_max_connections: None,
        valkey_url: Secret::new(valkey_url),
        public_origin: "http://localhost:5180".to_owned(),
        expose_docs: false,
        cookie_secure: true,
        hashing_slots: None,
        gemini_api_key: None,
        gemini_models: Vec::new(),
        log_filter: "info".to_owned(),
    }
}
