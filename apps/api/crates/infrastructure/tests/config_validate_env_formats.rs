mod common;

use common::env_with;
use pandu_infrastructure::config::{ConfigError, validate_env::validate_env};

fn rejected(name: &str, value: &str) -> ConfigError {
    validate_env(&env_with(name, value)).unwrap_err()
}

fn problem_of(error: &ConfigError, variable: &str) -> String {
    error
        .issues()
        .iter()
        .find(|issue| issue.variable == variable)
        .map_or_default(|issue| issue.problem.to_string())
}

#[test]
fn invalid_listen_addresses_are_rejected() {
    for value in [
        "127.0.0.1",
        "localhost:8080",
        "127.0.0.1:99999",
        " 127.0.0.1:8080",
        "nope",
    ] {
        let problem = problem_of(&rejected("PANDU_API_ADDR", value), "PANDU_API_ADDR");

        assert!(problem.contains("127.0.0.1:8080"), "{value}");
    }
}

#[test]
fn ipv4_and_ipv6_listen_addresses_are_accepted() {
    for value in ["0.0.0.0:9000", "[::1]:8080"] {
        let config = validate_env(&env_with("PANDU_API_ADDR", value)).unwrap();

        assert_eq!(config.api_addr, value.parse().unwrap());
    }
}

#[test]
fn docs_flag_accepts_only_true_and_false() {
    assert!(
        validate_env(&env_with("PANDU_EXPOSE_DOCS", "true"))
            .unwrap()
            .expose_docs
    );
    assert!(
        !validate_env(&env_with("PANDU_EXPOSE_DOCS", "false"))
            .unwrap()
            .expose_docs
    );
    for value in ["TRUE", "True", "1", "0", "yes", "on", " true"] {
        let error = rejected("PANDU_EXPOSE_DOCS", value);

        assert_eq!(
            problem_of(&error, "PANDU_EXPOSE_DOCS"),
            "must be true or false",
            "{value}"
        );
    }
}

#[test]
fn malformed_urls_are_rejected_by_variable_name() {
    let cases = [
        ("DATABASE_URL", "not a url"),
        ("DATABASE_URL", "mysql://127.0.0.1/pandu"),
        ("DATABASE_URL", "postgres://"),
        ("DATABASE_URL", "postgres:///pandu"),
        ("DATABASE_URL", "postgres://127.0.0.1:99999/pandu"),
        ("VALKEY_URL", "http://127.0.0.1:6379"),
        ("VALKEY_URL", "127.0.0.1:6379"),
    ];
    for (name, value) in cases {
        let problem = problem_of(&rejected(name, value), name);

        assert!(problem.starts_with("must be"), "{name}={value}");
    }
}

#[test]
fn well_formed_urls_for_every_supported_scheme_are_accepted() {
    for (name, value) in [
        ("DATABASE_URL", "postgresql://u:p@db.internal:5432/pandu"),
        ("VALKEY_URL", "rediss://:p@cache.internal:6380"),
    ] {
        assert!(validate_env(&env_with(name, value)).is_ok(), "{name}");
    }
}

#[test]
fn malformed_origins_are_rejected() {
    for value in [
        "localhost:5180",
        "http://localhost:5180/",
        "ftp://pandu.id",
        "http://",
    ] {
        let problem = problem_of(
            &rejected("PANDU_PUBLIC_ORIGIN", value),
            "PANDU_PUBLIC_ORIGIN",
        );

        assert!(problem.contains("origin"), "{value}");
    }
}

#[test]
fn cookie_security_accepts_only_true_and_false() {
    for (value, expected) in [("true", true), ("false", false)] {
        let config = validate_env(&env_with("PANDU_COOKIE_SECURE", value)).unwrap();

        assert_eq!(config.cookie_secure, expected);
    }
    for value in ["yes", "1", "TRUE", ""] {
        let error = rejected("PANDU_COOKIE_SECURE", value);

        assert_eq!(error.issues()[0].variable, "PANDU_COOKIE_SECURE", "{value}");
    }
}

#[test]
fn hashing_slots_accept_one_to_sixty_four_and_nothing_else() {
    for value in ["1", "64"] {
        let config = validate_env(&env_with("PASSWORD_HASHING_SLOTS", value)).unwrap();

        assert_eq!(config.hashing_slots.unwrap().to_string(), value);
    }
    for value in ["0", "65", "-1", "two", "1.5", " 2", ""] {
        let error = rejected("PASSWORD_HASHING_SLOTS", value);

        assert_eq!(
            error.issues()[0].variable,
            "PASSWORD_HASHING_SLOTS",
            "{value}"
        );
    }
}
