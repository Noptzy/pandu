mod common;

use std::net::SocketAddr;

use common::{env_with, valid_env};
use pandu_infrastructure::config::{
    AppConfig,
    env::{DEFAULT_API_ADDR, DEFAULT_LOG_FILTER},
    validate_env::validate_env,
};

fn config() -> AppConfig {
    validate_env(&valid_env()).unwrap()
}

#[test]
fn default_listen_address_is_loopback_port_8080() {
    assert_eq!(
        DEFAULT_API_ADDR,
        "127.0.0.1:8080".parse::<SocketAddr>().unwrap()
    );
}

#[test]
fn default_log_filter_is_info() {
    assert_eq!(DEFAULT_LOG_FILTER, "info");
}

#[test]
fn debug_output_hides_every_secret() {
    let printed = format!("{:?}", config());

    for secret in ["db-secret", "cache-secret", "gemini-secret"] {
        assert!(!printed.contains(secret), "{secret}");
    }
    assert!(printed.contains("redacted"));
}

#[test]
fn debug_output_keeps_plain_settings_readable() {
    let printed = format!("{:?}", config());

    assert!(printed.contains("http://localhost:5180"));
}

#[test]
fn config_clones_to_an_equal_value() {
    let original = config();

    assert_eq!(original.clone(), original);
}

#[test]
fn configs_built_from_different_environments_differ() {
    let other = env_with("PANDU_EXPOSE_DOCS", "false");

    assert_ne!(validate_env(&other).unwrap(), config());
}

#[test]
fn the_pool_size_is_read_only_when_it_is_given() {
    assert_eq!(config().database_max_connections, None);

    let config = validate_env(&env_with("DATABASE_MAX_CONNECTIONS", "20")).unwrap();

    assert_eq!(
        config
            .database_max_connections
            .map(std::num::NonZeroU32::get),
        Some(20)
    );
    assert!(validate_env(&env_with("DATABASE_MAX_CONNECTIONS", "0")).is_err());
}
