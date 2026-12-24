mod common;

use std::{cell::RefCell, collections::HashMap, num::NonZeroUsize};

use common::{env_with, valid_env};
use pandu_infrastructure::config::{
    ConfigError,
    env::{AppConfig, DEFAULT_API_ADDR},
    env_source::{EnvSource, EnvValue},
    validate_env::validate_env,
};

fn rejected(env: &HashMap<String, String>) -> ConfigError {
    validate_env(env).unwrap_err()
}

fn variables_of(error: &ConfigError) -> Vec<&'static str> {
    error.issues().iter().map(|issue| issue.variable).collect()
}

fn minimal_env() -> HashMap<String, String> {
    let mut env = valid_env();
    for name in [
        "PANDU_API_ADDR",
        "PANDU_EXPOSE_DOCS",
        "PANDU_COOKIE_SECURE",
        "PASSWORD_HASHING_SLOTS",
        "GEMINI_API_KEY",
        "RUST_LOG",
    ] {
        env.remove(name);
    }
    env
}

#[test]
fn complete_environment_becomes_a_typed_config() {
    let config: AppConfig = validate_env(&valid_env()).unwrap();

    assert_eq!(config.api_addr, "127.0.0.1:8080".parse().unwrap());
    assert_eq!(
        config.database_url.expose(),
        "postgres://pandu:db-secret@127.0.0.1:5432/pandu"
    );
    assert_eq!(
        config.valkey_url.expose(),
        "redis://:cache-secret@127.0.0.1:6379"
    );
    assert_eq!(config.public_origin, "http://localhost:5180");
    assert!(config.expose_docs);
    assert!(!config.cookie_secure);
    assert_eq!(config.hashing_slots, NonZeroUsize::new(2));
    assert_eq!(config.gemini_api_key.unwrap().expose(), "gemini-secret");
    assert_eq!(config.log_filter, "debug");
}

#[test]
fn optional_variables_fall_back_to_safe_defaults() {
    let config = validate_env(&minimal_env()).unwrap();

    assert_eq!(config.api_addr, DEFAULT_API_ADDR);
    assert!(!config.expose_docs);
    assert!(config.cookie_secure);
    assert!(config.hashing_slots.is_none());
    assert!(config.database_max_connections.is_none());
    assert!(config.gemini_api_key.is_none());
    assert_eq!(config.log_filter, "info");
}

#[test]
fn empty_or_blank_gemini_key_means_local_assistant_mode() {
    for value in ["", "   "] {
        let config = validate_env(&env_with("GEMINI_API_KEY", value)).unwrap();

        assert!(config.gemini_api_key.is_none());
    }
}

#[test]
fn several_problems_are_reported_together_in_reading_order() {
    let mut env = valid_env();
    env.remove("DATABASE_URL");
    env.insert("VALKEY_URL".to_owned(), String::new());
    env.insert("PANDU_EXPOSE_DOCS".to_owned(), "maybe".to_owned());

    let error = rejected(&env);

    assert_eq!(
        variables_of(&error),
        ["DATABASE_URL", "VALKEY_URL", "PANDU_EXPOSE_DOCS"]
    );
    let message = error.to_string();
    for name in variables_of(&error) {
        assert!(message.contains(name), "{name}");
    }
}

#[test]
fn empty_environment_reports_every_required_variable_and_nothing_else() {
    let error = rejected(&HashMap::new());

    assert_eq!(
        variables_of(&error),
        ["DATABASE_URL", "VALKEY_URL", "PANDU_PUBLIC_ORIGIN"]
    );
}

#[test]
fn error_messages_never_contain_secret_values() {
    let mut env = env_with("DATABASE_URL", "postgres://pandu:db-secret@/pandu");
    env.insert(
        "VALKEY_URL".to_owned(),
        "mysql://:cache-secret@host".to_owned(),
    );
    env.insert("PANDU_EXPOSE_DOCS".to_owned(), "gemini-secret".to_owned());

    let message = rejected(&env).to_string();

    for secret in ["db-secret", "cache-secret", "gemini-secret"] {
        assert!(!message.contains(secret), "{secret}");
    }
}

#[test]
fn non_unicode_values_are_reported_by_name() {
    struct Broken;

    impl EnvSource for Broken {
        fn read(&self, name: &str) -> EnvValue {
            match name {
                "DATABASE_URL" => EnvValue::NotUnicode,
                other => valid_env().read(other),
            }
        }
    }

    let error = validate_env(&Broken).unwrap_err();

    assert_eq!(variables_of(&error), ["DATABASE_URL"]);
    assert_eq!(
        error.issues()[0].problem.to_string(),
        "is not valid unicode"
    );
}

#[test]
fn each_variable_is_read_exactly_once() {
    struct Counting(RefCell<Vec<String>>);

    impl EnvSource for Counting {
        fn read(&self, name: &str) -> EnvValue {
            self.0.borrow_mut().push(name.to_owned());
            valid_env().read(name)
        }
    }

    let source = Counting(RefCell::new(Vec::new()));
    validate_env(&source).unwrap();
    let mut names = source.0.into_inner();
    names.sort();
    let total = names.len();
    names.dedup();

    assert_eq!(total, 11);
    assert_eq!(names.len(), 11);
}
