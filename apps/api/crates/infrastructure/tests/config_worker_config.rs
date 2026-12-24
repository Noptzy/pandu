mod common;

use std::collections::HashMap;

use common::{env_with, valid_env};
use pandu_infrastructure::config::{EmailConfig, Secret, worker_config::validate_worker_env};

fn variables(env: &HashMap<String, String>) -> Vec<&'static str> {
    let error = validate_worker_env(env).unwrap_err();
    error.issues().iter().map(|issue| issue.variable).collect()
}

#[test]
fn a_complete_environment_becomes_a_typed_config() {
    let config = validate_worker_env(&valid_env()).unwrap();

    assert_eq!(
        config.database_url.expose(),
        "postgres://pandu:db-secret@127.0.0.1:5432/pandu"
    );
    assert_eq!(config.public_origin, "http://localhost:5180");
    assert_eq!(
        config.email,
        EmailConfig::Smtp {
            url: Secret::new("smtp://127.0.0.1:1025")
        }
    );
    assert_eq!(config.email_from, "noreply@pandu.local");
    assert_eq!(config.log_filter, "debug");
}

#[test]
fn the_cache_and_the_model_are_none_of_its_business() {
    let mut env = valid_env();
    env.remove("VALKEY_URL");
    env.remove("GEMINI_API_KEY");
    env.remove("RUST_LOG");

    assert_eq!(validate_worker_env(&env).unwrap().log_filter, "info");
}

#[test]
fn an_empty_environment_reports_every_required_variable() {
    assert_eq!(
        variables(&HashMap::new()),
        [
            "DATABASE_URL",
            "PANDU_PUBLIC_ORIGIN",
            "EMAIL_API_URL",
            "EMAIL_API_KEY",
            "EMAIL_FROM"
        ]
    );
}

#[test]
fn malformed_sender_addresses_and_smtp_urls_are_rejected_by_name() {
    for value in [
        "noreply",
        "@pandu.id",
        "noreply@",
        "PANDU <noreply@pandu.id>",
    ] {
        assert_eq!(variables(&env_with("EMAIL_FROM", value)), ["EMAIL_FROM"]);
    }
    for value in ["smtp://", "smtp://host:abc", "smtps://mail.internal:465"] {
        assert_eq!(variables(&env_with("SMTP_URL", value)), ["SMTP_URL"]);
    }
}

#[test]
fn error_messages_never_contain_secret_values() {
    let env = env_with("DATABASE_URL", "postgres://pandu:db-secret@/pandu");

    let message = validate_worker_env(&env).unwrap_err().to_string();

    assert!(!message.contains("db-secret"));
}
