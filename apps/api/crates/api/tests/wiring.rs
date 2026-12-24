#[path = "common/config.rs"]
mod config;

use std::net::TcpListener;

use config::config;
use pandu_api::wiring::{WiringError, build_state};

fn closed_port() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free port exists");
    let address = listener.local_addr().expect("address is known").to_string();
    drop(listener);
    address
}

#[tokio::test]
async fn an_unreachable_database_is_named_by_host_and_port_only() {
    let address = closed_port();
    let url = format!("postgres://pandu:leaky-db-password@{address}/pandu");

    let error = build_state(&config(&url, "redis://127.0.0.1:1"))
        .await
        .err()
        .expect("fails");

    assert_eq!(error, WiringError::Database(address));
    assert!(!error.to_string().contains("leaky-db-password"));
    assert!(error.to_string().starts_with("cannot reach postgres at"));
}

#[tokio::test]
async fn a_url_that_is_not_postgres_fails_as_the_database() {
    let error = build_state(&config(
        "mysql://u:p@127.0.0.1:3306/d",
        "redis://127.0.0.1:1",
    ))
    .await
    .err()
    .expect("fails");

    assert!(matches!(error, WiringError::Database(_)));
}

#[cfg(feature = "integration")]
mod with_containers {
    use pandu_presentation::build_router;
    use pandu_testkit::{start_postgres, start_valkey};
    use serde_json::Value;

    use super::*;

    #[tokio::test]
    async fn an_unreachable_cache_is_named_by_host_and_port_only() {
        let postgres = start_postgres().await.expect("postgres starts");
        let address = closed_port();
        let url = format!("redis://:leaky-cache-password@{address}");

        let error = build_state(&config(&postgres.url, &url))
            .await
            .err()
            .expect("fails");

        assert_eq!(error, WiringError::Valkey(address));
        assert!(!error.to_string().contains("leaky-cache-password"));
    }

    #[tokio::test]
    async fn reachable_stores_give_a_state_that_serves_real_requests() {
        let postgres = start_postgres().await.expect("postgres starts");
        let valkey = start_valkey().await.expect("valkey starts");
        let state = build_state(&config(&postgres.url, &valkey.url))
            .await
            .expect("connects");
        let server = axum_test::TestServer::new(build_router(state));

        server.get("/api/health").await.assert_status_ok();
        let areas = server.get("/api/map/areas").await;
        areas.assert_status(axum::http::StatusCode::SERVICE_UNAVAILABLE);
        areas.assert_header("content-type", "application/problem+json");
        areas.assert_header("cache-control", "no-store");
        assert_eq!(areas.json::<Value>()["code"], "UNAVAILABLE");
        let list = server.get("/api/areas?profile=coffee").await;
        list.assert_status_ok();
        assert_eq!(list.json::<Value>()["data"].as_array().unwrap().len(), 0);
    }
}
