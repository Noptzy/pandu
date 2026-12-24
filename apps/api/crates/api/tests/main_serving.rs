#![cfg(feature = "integration")]

#[path = "common/command.rs"]
mod command;
#[path = "common/free_addr.rs"]
mod free_addr;
#[path = "common/health.rs"]
mod health;
#[path = "common/serving.rs"]
mod serving;

use std::process::Output;

use command::command;
use free_addr::free_addr;
use health::run_health;
use pandu_testkit::{start_postgres, start_valkey};
use serving::{start_server, stop, wait_until_healthy};

fn printed(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[tokio::test]
async fn server_answers_health_and_the_health_command_exits_zero() {
    let postgres = start_postgres().await.expect("postgres starts");
    let valkey = start_valkey().await.expect("valkey starts");
    let addr = free_addr();

    let (healthy, exit_code) = tokio::task::spawn_blocking(move || {
        let server = start_server(&[
            ("PANDU_API_ADDR", Some(&addr)),
            ("DATABASE_URL", Some(&postgres.url)),
            ("VALKEY_URL", Some(&valkey.url)),
        ]);
        let healthy = wait_until_healthy(&addr);
        let exit_code = run_health(&addr).status.code();
        stop(server);
        (healthy, exit_code)
    })
    .await
    .unwrap();

    assert!(healthy);
    assert_eq!(exit_code, Some(0));
}

#[tokio::test]
async fn server_fails_fast_naming_valkey_when_only_the_cache_is_unreachable() {
    let postgres = start_postgres().await.expect("postgres starts");
    let cache = free_addr();
    let url = format!("redis://:leaky-cache-password@{cache}");

    let output = tokio::task::spawn_blocking(move || {
        command(&[
            ("PANDU_API_ADDR", Some(&free_addr())),
            ("DATABASE_URL", Some(&postgres.url)),
            ("VALKEY_URL", Some(&url)),
        ])
        .output()
        .unwrap()
    })
    .await
    .unwrap();
    let text = printed(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(text.contains("cannot reach valkey at"), "{text}");
    assert!(text.contains(&cache), "{text}");
    assert!(!text.contains("leaky-cache-password"), "{text}");
}

#[tokio::test]
async fn server_fails_fast_naming_postgres_when_the_password_is_wrong() {
    let postgres = start_postgres().await.expect("postgres starts");
    let url = postgres
        .url
        .replace("pandu_app:pandu_app@", "pandu_app:salah-sekali@");

    let output = tokio::task::spawn_blocking(move || {
        command(&[
            ("PANDU_API_ADDR", Some(&free_addr())),
            ("DATABASE_URL", Some(&url)),
        ])
        .output()
        .unwrap()
    })
    .await
    .unwrap();
    let text = printed(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(text.contains("cannot reach postgres at"), "{text}");
    assert!(!text.contains("salah-sekali"), "{text}");
}
