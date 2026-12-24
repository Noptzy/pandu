use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    response::Response,
    routing::get,
};
use pandu_presentation::layers;
use tokio::sync::Notify;
use tower::ServiceExt;

struct Busy {
    router: Router,
    entered: Arc<Notify>,
    release: Arc<Notify>,
}

fn busy(max_in_flight: usize) -> Busy {
    let (entered, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (inside, gate) = (Arc::clone(&entered), Arc::clone(&release));
    let slow = move || {
        let (inside, gate) = (Arc::clone(&inside), Arc::clone(&gate));
        async move {
            inside.notify_one();
            gate.notified().await;
            "selesai"
        }
    };
    let router = Router::new()
        .route("/api/slow", get(slow))
        .route("/api/other", get(|| async { "baik" }))
        .route("/api/health", get(|| async { "hidup" }));
    Busy {
        router: layers::apply(router, max_in_flight),
        entered,
        release,
    }
}

async fn ask(router: &Router, path: &str) -> Response {
    let request = Request::get(path).body(Body::empty()).unwrap();
    router.clone().oneshot(request).await.unwrap()
}

#[tokio::test]
async fn a_full_server_refuses_at_once_and_accepts_again_when_a_slot_is_free() {
    let busy = busy(1);
    let first = tokio::spawn({
        let router = busy.router.clone();
        async move { ask(&router, "/api/slow").await }
    });
    busy.entered.notified().await;

    let refused = ask(&busy.router, "/api/other").await;
    busy.release.notify_one();
    let finished = first.await.unwrap();
    let accepted = ask(&busy.router, "/api/other").await;

    assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(refused.headers()["retry-after"], "5");
    assert_eq!(
        refused.headers()["content-type"],
        "application/problem+json"
    );
    assert!(refused.headers().contains_key("x-request-id"));
    assert_eq!(finished.status(), StatusCode::OK);
    assert_eq!(accepted.status(), StatusCode::OK);
}

#[tokio::test]
async fn liveness_answers_even_when_there_is_no_slot_at_all() {
    let full = busy(0);

    let health = ask(&full.router, "/api/health").await;
    let other = ask(&full.router, "/api/other").await;

    assert_eq!(health.status(), StatusCode::OK);
    assert_eq!(other.status(), StatusCode::SERVICE_UNAVAILABLE);
}
