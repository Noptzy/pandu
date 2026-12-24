mod common;

use std::collections::HashMap;

use common::{env_with, valid_env};
use pandu_infrastructure::config::{
    ConfigError, EmailConfig, Secret, worker_config::validate_worker_env,
};

fn without_smtp() -> HashMap<String, String> {
    let mut env = valid_env();
    env.remove("SMTP_URL");
    env
}

fn with_api(mut env: HashMap<String, String>) -> HashMap<String, String> {
    env.insert(
        "EMAIL_API_URL".to_owned(),
        "https://api.resend.com/emails".to_owned(),
    );
    env.insert("EMAIL_API_KEY".to_owned(), "re_kunci-rahasia".to_owned());
    env
}

fn issues_of(error: &ConfigError) -> Vec<String> {
    error.issues().iter().map(ToString::to_string).collect()
}

#[test]
fn smtp_url_selects_the_smtp_transport() {
    let config = validate_worker_env(&valid_env()).unwrap();

    assert_eq!(
        config.email,
        EmailConfig::Smtp {
            url: Secret::new("smtp://127.0.0.1:1025")
        }
    );
}

#[test]
fn without_smtp_the_http_service_is_selected() {
    let config = validate_worker_env(&with_api(without_smtp())).unwrap();

    assert_eq!(
        config.email,
        EmailConfig::Http {
            api_url: Secret::new("https://api.resend.com/emails"),
            api_key: Secret::new("re_kunci-rahasia"),
        }
    );
}

#[test]
fn a_blank_smtp_url_counts_as_absent() {
    for blank in ["", "   ", "\t"] {
        let mut env = with_api(without_smtp());
        env.insert("SMTP_URL".to_owned(), blank.to_owned());

        let config = validate_worker_env(&env).unwrap();

        assert!(
            matches!(config.email, EmailConfig::Http { .. }),
            "{blank:?}"
        );
    }
}

#[test]
fn configuring_both_transports_is_refused_instead_of_silently_picking_one() {
    let error = validate_worker_env(&with_api(valid_env())).unwrap_err();

    assert_eq!(error.issues().len(), 1);
    assert_eq!(error.issues()[0].variable, "SMTP_URL");
    assert!(!error.to_string().contains("rahasia"));
}

#[test]
fn a_public_smtp_host_needs_the_explicit_opt_in() {
    for url in [
        "smtp://smtp.gmail.com:587",
        "smtp://203.0.113.5:25",
        "smtp://[2001:db8::1]:25",
    ] {
        let refused = validate_worker_env(&env_with("SMTP_URL", url)).unwrap_err();
        assert_eq!(refused.issues()[0].variable, "SMTP_URL", "{url}");
        assert!(refused.to_string().contains("EMAIL_ALLOW_PLAIN_SMTP"));

        let mut env = env_with("SMTP_URL", url);
        env.insert("EMAIL_ALLOW_PLAIN_SMTP".to_owned(), "true".to_owned());
        assert!(validate_worker_env(&env).is_ok(), "{url}");
    }
}

#[test]
fn private_and_local_smtp_hosts_need_no_opt_in() {
    for url in [
        "smtp://localhost:1025",
        "smtp://mailpit:1025",
        "smtp://10.0.0.7:25",
        "smtp://[::1]:1025",
        "smtp://mail.internal:25",
    ] {
        assert!(
            validate_worker_env(&env_with("SMTP_URL", url)).is_ok(),
            "{url}"
        );
    }
}

#[test]
fn a_blank_opt_in_means_no_and_a_vague_one_is_reported() {
    let mut env = env_with("SMTP_URL", "smtp://smtp.gmail.com:587");
    env.insert("EMAIL_ALLOW_PLAIN_SMTP".to_owned(), String::new());
    assert!(validate_worker_env(&env).is_err());

    env.insert("EMAIL_ALLOW_PLAIN_SMTP".to_owned(), "mungkin".to_owned());
    let error = validate_worker_env(&env).unwrap_err();
    assert_eq!(error.issues()[0].variable, "EMAIL_ALLOW_PLAIN_SMTP");
}

#[test]
fn with_neither_transport_both_api_variables_are_named() {
    let error = validate_worker_env(&without_smtp()).unwrap_err();

    assert_eq!(
        issues_of(&error),
        ["EMAIL_API_URL is missing", "EMAIL_API_KEY is missing"]
    );
}

#[test]
fn a_blank_smtp_url_with_neither_api_variable_fails_fast_by_name() {
    let mut env = valid_env();
    env.insert("SMTP_URL".to_owned(), String::new());

    let message = validate_worker_env(&env).unwrap_err().to_string();

    assert!(message.contains("EMAIL_API_URL"));
    assert!(message.contains("EMAIL_API_KEY"));
    assert!(!message.contains("SMTP_URL"));
}

#[test]
fn a_half_configured_http_service_names_the_missing_variable() {
    for (missing, present) in [
        ("EMAIL_API_KEY", "EMAIL_API_URL"),
        ("EMAIL_API_URL", "EMAIL_API_KEY"),
    ] {
        let mut env = with_api(without_smtp());
        env.remove(missing);

        let error = validate_worker_env(&env).unwrap_err();

        assert_eq!(issues_of(&error), [format!("{missing} is missing")]);
        assert!(!error.to_string().contains(present));
    }
}

#[test]
fn an_invalid_api_url_or_key_is_reported_and_never_echoed() {
    let mut env = with_api(without_smtp());
    env.insert("EMAIL_API_URL".to_owned(), "ftp://rahasia-host".to_owned());
    env.insert("EMAIL_API_KEY".to_owned(), "kunci dengan spasi".to_owned());

    let error = validate_worker_env(&env).unwrap_err();

    assert_eq!(error.issues().len(), 2);
    assert!(!error.to_string().contains("rahasia"));
    assert!(!error.to_string().contains("dengan spasi"));
}

#[test]
fn blank_api_variables_beside_smtp_are_fine() {
    let mut env = valid_env();
    env.insert("EMAIL_API_URL".to_owned(), String::new());
    env.insert("EMAIL_API_KEY".to_owned(), "  ".to_owned());

    assert!(validate_worker_env(&env).is_ok());
}

#[test]
fn an_invalid_smtp_url_is_reported_instead_of_falling_back_to_the_api() {
    let env = with_api(env_with("SMTP_URL", "smtps://mail.internal:465"));

    let error = validate_worker_env(&env).unwrap_err();

    assert_eq!(error.issues().len(), 1);
    assert_eq!(error.issues()[0].variable, "SMTP_URL");
}

#[test]
fn email_from_is_required_whatever_the_transport() {
    for env in [valid_env(), with_api(without_smtp())] {
        let mut env = env;
        env.remove("EMAIL_FROM");

        let error = validate_worker_env(&env).unwrap_err();

        assert_eq!(issues_of(&error), ["EMAIL_FROM is missing"]);
    }
}
