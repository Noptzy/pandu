mod common;

use std::collections::HashMap;

use common::{env_with, valid_env};
use pandu_infrastructure::config::{ConfigError, validate_env::validate_env};

const REQUIRED: [&str; 3] = ["DATABASE_URL", "VALKEY_URL", "PANDU_PUBLIC_ORIGIN"];

const NOT_EMPTY: [&str; 3] = ["PANDU_API_ADDR", "PANDU_EXPOSE_DOCS", "RUST_LOG"];

fn rejected(env: &HashMap<String, String>) -> ConfigError {
    validate_env(env).unwrap_err()
}

fn problem_of(error: &ConfigError, variable: &str) -> String {
    error
        .issues()
        .iter()
        .find(|issue| issue.variable == variable)
        .map_or_default(|issue| issue.problem.to_string())
}

#[test]
fn each_required_variable_is_reported_by_name_when_missing() {
    for name in REQUIRED {
        let mut env: HashMap<String, String> = valid_env();
        env.remove(name);

        let error = rejected(&env);

        assert_eq!(error.issues().len(), 1, "{name}");
        assert_eq!(problem_of(&error, name), "is missing", "{name}");
        assert!(error.to_string().contains(name), "{name}");
    }
}

#[test]
fn each_variable_is_reported_by_name_when_empty() {
    for name in REQUIRED.iter().chain(NOT_EMPTY.iter()) {
        let error = rejected(&env_with(name, ""));

        assert_eq!(error.issues().len(), 1, "{name}");
        assert_eq!(problem_of(&error, name), "is empty", "{name}");
    }
}

#[test]
fn whitespace_only_values_count_as_empty() {
    for name in REQUIRED.iter().chain(NOT_EMPTY.iter()) {
        for value in ["   ", "\t", " \t "] {
            let error = rejected(&env_with(name, value));

            assert_eq!(problem_of(&error, name), "is empty", "{name}");
        }
    }
}

#[test]
fn optional_variables_may_be_absent_without_error() {
    for name in [
        "PANDU_API_ADDR",
        "PANDU_EXPOSE_DOCS",
        "GEMINI_API_KEY",
        "RUST_LOG",
    ] {
        let mut env = valid_env();
        env.remove(name);

        assert!(validate_env(&env).is_ok(), "{name}");
    }
}
