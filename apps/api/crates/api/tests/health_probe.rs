#[path = "common/app_state.rs"]
mod app_state;

use std::{net::SocketAddr, time::Duration};

use axum::{Router, http::StatusCode, response::Redirect, routing::get};
use pandu_api::health_probe::{PROBE_TIMEOUT, ProbeError, probe, probe_url};
use pandu_presentation::{AppState, build_router};
use tokio::net::TcpListener;

fn state() -> AppState {
    app_state::app_state(false)
}

async fn spawn(router: Router) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, router).await });
    addr
}

fn socket(raw: &str) -> SocketAddr {
    raw.parse().unwrap()
}

#[test]
fn unspecified_ipv4_is_probed_through_loopback() {
    assert_eq!(
        probe_url(socket("0.0.0.0:8080")),
        "http://127.0.0.1:8080/api/health"
    );
}

#[test]
fn unspecified_ipv6_is_probed_through_loopback() {
    assert_eq!(
        probe_url(socket("[::]:8080")),
        "http://[::1]:8080/api/health"
    );
}

#[test]
fn specific_addresses_are_kept() {
    assert_eq!(
        probe_url(socket("10.1.2.3:9000")),
        "http://10.1.2.3:9000/api/health"
    );
    assert_eq!(
        probe_url(socket("[fe80::1]:9000")),
        "http://[fe80::1]:9000/api/health"
    );
}

#[tokio::test]
async fn healthy_server_passes() {
    let addr = spawn(build_router(state())).await;

    assert!(probe(&probe_url(addr), PROBE_TIMEOUT).await.is_ok());
}

#[tokio::test]
async fn closed_port_fails() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = probe_url(listener.local_addr().unwrap());
    drop(listener);

    let error = probe(&url, PROBE_TIMEOUT).await.unwrap_err();

    assert!(matches!(error, ProbeError::Request(_)));
}

#[tokio::test]
async fn server_error_fails_with_the_status() {
    let router = Router::new().route(
        "/api/health",
        get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
    );
    let addr = spawn(router).await;

    let error = probe(&probe_url(addr), PROBE_TIMEOUT).await.unwrap_err();

    assert!(matches!(
        error,
        ProbeError::Unhealthy(StatusCode::INTERNAL_SERVER_ERROR)
    ));
}

#[tokio::test]
async fn missing_endpoint_fails() {
    let addr = spawn(Router::new()).await;

    let error = probe(&probe_url(addr), PROBE_TIMEOUT).await.unwrap_err();

    assert!(matches!(
        error,
        ProbeError::Unhealthy(StatusCode::NOT_FOUND)
    ));
}

#[tokio::test]
async fn redirect_is_not_followed_and_counts_as_unhealthy() {
    let router = Router::new()
        .route(
            "/api/health",
            get(|| async { Redirect::temporary("/elsewhere") }),
        )
        .route("/elsewhere", get(|| async { StatusCode::OK }));
    let addr = spawn(router).await;

    let error = probe(&probe_url(addr), PROBE_TIMEOUT).await.unwrap_err();

    assert!(matches!(error, ProbeError::Unhealthy(_)));
}

#[tokio::test]
async fn non_200_success_counts_as_unhealthy() {
    let router = Router::new().route("/api/health", get(|| async { StatusCode::NO_CONTENT }));
    let addr = spawn(router).await;

    let error = probe(&probe_url(addr), PROBE_TIMEOUT).await.unwrap_err();

    assert!(matches!(
        error,
        ProbeError::Unhealthy(StatusCode::NO_CONTENT)
    ));
}

#[tokio::test]
async fn slow_server_times_out() {
    let router = Router::new().route(
        "/api/health",
        get(|| async {
            tokio::time::sleep(Duration::from_secs(5)).await;
            StatusCode::OK
        }),
    );
    let addr = spawn(router).await;

    let error = probe(&probe_url(addr), Duration::from_millis(200))
        .await
        .unwrap_err();

    assert!(matches!(error, ProbeError::Request(source) if source.is_timeout()));
}

#[tokio::test]
async fn malformed_url_fails() {
    assert!(probe("not a url", PROBE_TIMEOUT).await.is_err());
}
