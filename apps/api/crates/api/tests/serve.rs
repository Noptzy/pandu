#[path = "common/app_state.rs"]
mod app_state;

use std::time::Duration;

use pandu_api::{
    health_probe::{PROBE_TIMEOUT, probe, probe_url},
    serve::serve,
};
use pandu_presentation::AppState;
use tokio::{net::TcpListener, sync::oneshot, time::timeout};

fn state(expose_docs: bool) -> AppState {
    app_state::app_state(expose_docs)
}

async fn listener() -> TcpListener {
    TcpListener::bind("127.0.0.1:0").await.unwrap()
}

#[tokio::test]
async fn serves_health_until_shutdown_then_stops_cleanly() {
    let listener = listener().await;
    let url = probe_url(listener.local_addr().unwrap());
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(serve(listener, state(false), async move {
        let _ = stopped.await;
    }));

    probe(&url, PROBE_TIMEOUT).await.unwrap();
    stop.send(()).unwrap();

    let outcome = timeout(Duration::from_secs(5), server).await.unwrap();
    assert!(outcome.unwrap().is_ok());
}

#[tokio::test]
async fn stops_promptly_when_shutdown_is_already_signalled() {
    let outcome = timeout(
        Duration::from_secs(5),
        serve(listener().await, state(false), async {}),
    )
    .await;

    assert!(outcome.unwrap().is_ok());
}

#[tokio::test]
async fn refuses_connections_after_shutdown() {
    let listener = listener().await;
    let url = probe_url(listener.local_addr().unwrap());
    let server = tokio::spawn(serve(listener, state(false), async {}));
    server.await.unwrap().unwrap();

    assert!(probe(&url, PROBE_TIMEOUT).await.is_err());
}

#[tokio::test]
async fn docs_follow_the_state_given_to_the_server() {
    let listener = listener().await;
    let base = probe_url(listener.local_addr().unwrap()).replace("/health", "");
    tokio::spawn(serve(listener, state(true), std::future::pending()));

    probe(&format!("{base}/docs"), PROBE_TIMEOUT).await.unwrap();
}

#[tokio::test]
async fn docs_are_not_served_when_the_state_hides_them() {
    let listener = listener().await;
    let base = probe_url(listener.local_addr().unwrap()).replace("/health", "");
    tokio::spawn(serve(listener, state(false), std::future::pending()));

    assert!(probe(&format!("{base}/docs"), PROBE_TIMEOUT).await.is_err());
}
