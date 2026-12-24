#[path = "common/command.rs"]
mod command;
#[path = "common/free_addr.rs"]
mod free_addr;
#[path = "common/health.rs"]
mod health;

use std::{
    process::Output,
    time::{Duration, Instant},
};

use command::command;
use free_addr::free_addr;
use health::run_health;

const FAIL_FAST_WITHIN: Duration = Duration::from_secs(20);

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn everything_printed(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn health_command_exits_with_one_when_nothing_listens() {
    let output = run_health(&free_addr());

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr_of(&output).contains("health request failed"));
}

#[test]
fn health_command_exits_with_one_when_the_address_is_invalid() {
    let output = run_health("not-an-address");

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr_of(&output).contains("PANDU_API_ADDR"));
}

#[test]
fn unknown_command_exits_with_two() {
    let output = command(&[]).arg("explode").output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr_of(&output).contains("openapi"));
}

#[test]
fn server_fails_fast_and_names_the_missing_variable() {
    let output = command(&[("DATABASE_URL", None)]).output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr_of(&output).contains("DATABASE_URL is missing"));
}

#[test]
fn server_reports_every_problem_at_once_without_leaking_secrets() {
    let output = command(&[
        ("DATABASE_URL", Some("mysql://root:leaky-password@host/db")),
        ("VALKEY_URL", Some("")),
        ("PANDU_EXPOSE_DOCS", Some("maybe")),
    ])
    .output()
    .unwrap();
    let message = stderr_of(&output);

    assert_eq!(output.status.code(), Some(1));
    for name in ["DATABASE_URL", "VALKEY_URL", "PANDU_EXPOSE_DOCS"] {
        assert!(message.contains(name), "{name}");
    }
    assert!(!message.contains("leaky-password"));
}

#[test]
fn server_with_an_empty_address_exits_with_one_and_names_it() {
    let output = command(&[("PANDU_API_ADDR", Some(""))]).output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr_of(&output).contains("PANDU_API_ADDR is empty"));
}

#[test]
fn server_fails_fast_naming_the_database_when_it_is_unreachable() {
    let database = free_addr();
    let url = format!("postgres://pandu:leaky-db-password@{database}/pandu");
    let started = Instant::now();

    let output = command(&[
        ("PANDU_API_ADDR", Some(&free_addr())),
        ("DATABASE_URL", Some(&url)),
    ])
    .output()
    .unwrap();
    let printed = everything_printed(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(started.elapsed() < FAIL_FAST_WITHIN);
    assert!(printed.contains("cannot reach postgres at"), "{printed}");
    assert!(printed.contains(&database), "{printed}");
    assert!(!printed.contains("leaky-db-password"), "{printed}");
}

#[test]
fn server_never_prints_the_valkey_password_either() {
    let url = format!("redis://:leaky-cache-password@{}", free_addr());

    let output = command(&[
        ("PANDU_API_ADDR", Some(&free_addr())),
        (
            "DATABASE_URL",
            Some(&format!("postgres://u:p@{}/d", free_addr())),
        ),
        ("VALKEY_URL", Some(&url)),
    ])
    .output()
    .unwrap();

    assert!(!everything_printed(&output).contains("leaky-cache-password"));
}
