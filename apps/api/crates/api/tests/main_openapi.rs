#[path = "common/command.rs"]
mod command;

use std::{
    process::Output,
    time::{Duration, Instant},
};

use command::command;
use serde_json::Value;

const APP_VARIABLES: [&str; 13] = [
    "PANDU_API_ADDR",
    "DATABASE_URL",
    "VALKEY_URL",
    "PANDU_PUBLIC_ORIGIN",
    "PANDU_EXPOSE_DOCS",
    "PANDU_COOKIE_SECURE",
    "PASSWORD_HASHING_SLOTS",
    "SMTP_URL",
    "EMAIL_API_URL",
    "EMAIL_API_KEY",
    "EMAIL_FROM",
    "GEMINI_API_KEY",
    "RUST_LOG",
];

fn export(overrides: &[(&str, Option<&str>)]) -> Output {
    command(overrides).arg("openapi").output().unwrap()
}

fn export_without_environment() -> Output {
    let cleared: Vec<(&str, Option<&str>)> =
        APP_VARIABLES.iter().map(|name| (*name, None)).collect();
    export(&cleared)
}

#[test]
fn prints_a_valid_openapi_document_to_stdout_and_nothing_to_stderr() {
    let output = export(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let document: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(document["openapi"].as_str().unwrap().starts_with("3.1"));
}

#[test]
fn lists_every_path() {
    let document: Value = serde_json::from_slice(&export(&[]).stdout).unwrap();

    let paths: Vec<&str> = document["paths"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        paths,
        [
            "/approvals",
            "/approvals/{id}/approve",
            "/approvals/{id}/reject",
            "/areas",
            "/areas/compare",
            "/areas/{id}",
            "/assistant/conversations",
            "/assistant/conversations/{id}",
            "/assistant/messages",
            "/auth/activity",
            "/auth/forgot-password",
            "/auth/login",
            "/auth/logout",
            "/auth/me",
            "/auth/register",
            "/auth/reset-password",
            "/business",
            "/health",
            "/map/areas",
            "/map/points",
            "/menu",
            "/menu/{id}",
            "/production/plan",
            "/production/priority",
            "/production/weights",
            "/readyz",
            "/sales",
            "/sales/duplicates",
            "/sales/duplicates/removal-request",
            "/sales/import",
            "/sales/import/preview",
            "/sales/{id}",
            "/watchlist",
            "/watchlist/{id}"
        ]
    );
}

#[test]
fn two_runs_print_identical_bytes() {
    assert_eq!(export(&[]).stdout, export(&[]).stdout);
}

#[test]
fn needs_no_environment_at_all() {
    let output = export_without_environment();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, export(&[]).stdout);
}

#[test]
fn never_touches_the_database_or_the_cache() {
    let started = Instant::now();

    let output = export(&[
        ("DATABASE_URL", Some("postgres://u:p@127.0.0.1:1/d")),
        ("VALKEY_URL", Some("redis://127.0.0.1:1")),
    ]);

    assert_eq!(output.status.code(), Some(0));
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn ends_with_a_single_newline() {
    let output = export(&[]);

    assert!(output.stdout.ends_with(b"}\n"));
}
