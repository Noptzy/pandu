use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use axum::{
    Extension, Router, body::Body, http::Request, http::StatusCode, middleware::from_fn,
    response::Response, routing::post,
};
use pandu_application::auth::AuthenticatedOwner;
use pandu_application::idempotency::IdempotencyUseCases;
use pandu_domain::StorageError;
use pandu_presentation::middleware::{IDEMPOTENCY_KEY_HEADER, Replays, answer_once};
use pandu_testkit::{FakeIdempotencyStore, fake_auth_ports};
use tokio::time::{sleep, timeout};
use tower::ServiceExt;
use uuid::Uuid;

const KEY: Uuid = Uuid::from_u128(9);
const BUSINESS: Uuid = Uuid::from_u128(1);
const WORK: Duration = Duration::from_secs(3);

struct World {
    router: Router,
    store: FakeIdempotencyStore,
    runs: Arc<AtomicU32>,
}

fn world() -> World {
    let store = FakeIdempotencyStore::default();
    let runs = Arc::new(AtomicU32::new(0));
    let counted = Arc::clone(&runs);
    let slow = move || {
        let counted = Arc::clone(&counted);
        async move {
            counted.fetch_add(1, Ordering::SeqCst);
            sleep(WORK).await;
            "selesai"
        }
    };
    let catalog = IdempotencyUseCases::new(store.clone(), fake_auth_ports().clock);
    let owner = AuthenticatedOwner {
        user_id: Uuid::from_u128(2),
        business_id: BUSINESS,
    };
    let router = Router::new()
        .route("/lambat", post(slow))
        .route("/rusak", post(async || -> () { panic!("rusak") }))
        .route_layer(from_fn(answer_once))
        .layer(Extension(owner))
        .layer(Extension(Replays(Arc::new(catalog))));
    World {
        router,
        store,
        runs,
    }
}

async fn send(world: &World, path: &str) -> Response {
    let request = Request::post(path)
        .header(IDEMPOTENCY_KEY_HEADER, KEY.to_string())
        .body(Body::empty())
        .unwrap();
    world.router.clone().oneshot(request).await.unwrap()
}

#[tokio::test(start_paused = true)]
async fn a_caller_who_leaves_finds_the_finished_answer_on_the_next_try() {
    let world = world();

    let left = timeout(WORK / 2, send(&world, "/lambat")).await;
    let too_early = send(&world, "/lambat").await;
    sleep(WORK).await;
    let later = send(&world, "/lambat").await;

    assert!(left.is_err());
    assert_eq!(too_early.status(), StatusCode::CONFLICT);
    assert_eq!(later.status(), StatusCode::OK);
    assert_eq!(world.runs.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn simultaneous_repeats_run_the_work_once() {
    let world = world();

    let (first, second) = tokio::join!(send(&world, "/lambat"), send(&world, "/lambat"));

    let mut statuses = [first.status(), second.status()];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);
    assert_eq!(world.runs.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn an_unreachable_store_stops_the_request_before_it_runs() {
    let world = world();
    world.store.fail_next_with(StorageError::Unavailable);

    let response = send(&world, "/lambat").await;

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(world.runs.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn an_answer_that_cannot_be_kept_still_reaches_the_caller() {
    let world = world();
    let store = world.store.clone();

    let (response, ()) = tokio::join!(send(&world, "/lambat"), async {
        sleep(WORK / 2).await;
        store.fail_next_with(StorageError::Unavailable);
    });

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_panic_travels_on_and_frees_the_key() {
    let world = world();
    let router = world.router.clone();
    let request = Request::post("/rusak")
        .header(IDEMPOTENCY_KEY_HEADER, KEY.to_string())
        .body(Body::empty())
        .unwrap();

    let outcome = tokio::spawn(router.oneshot(request)).await;

    assert!(outcome.unwrap_err().is_panic());
    assert_eq!(world.store.kept(BUSINESS, KEY), None);
}
