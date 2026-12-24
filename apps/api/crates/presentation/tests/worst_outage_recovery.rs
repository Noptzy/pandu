#![cfg(feature = "integration")]

#[path = "common/real_stack.rs"]
mod real_stack;

use std::time::{Duration, Instant};

use axum::http::StatusCode;
use pandu_testkit::ORIGIN;
use real_stack::{RealStack, real_stack};
use sea_orm::{EntityTrait, PaginatorTrait};
use serde_json::json;

const PATIENCE: Duration = Duration::from_secs(20);

async fn signed_in(stack: &RealStack) -> String {
    let response = stack
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&json!({
            "name": "Rani Lestari",
            "email": "rani@kopisenja.id",
            "password": "kata-sandi-panjang",
            "businessName": "Kopi Senja"
        }))
        .await;
    response.assert_status(StatusCode::CREATED);
    let line = response.header("set-cookie").to_str().unwrap().to_owned();
    line.split(';').next().unwrap().to_owned()
}

async fn business(stack: &RealStack, cookie: &str) -> (StatusCode, String, Duration) {
    let started = Instant::now();
    let response = stack
        .server
        .get("/api/business")
        .add_header("cookie", cookie)
        .await;
    (response.status_code(), response.text(), started.elapsed())
}

async fn recovered(stack: &RealStack, cookie: &str) -> bool {
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        if business(stack, cookie).await.0 == StatusCode::OK {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    false
}

fn assert_clean_503((status, body, waited): (StatusCode, String, Duration)) {
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert!(waited < PATIENCE, "{waited:?}");
    for leak in ["postgres", "redis", "sqlx", "timed out"] {
        assert!(!body.to_lowercase().contains(leak), "{body}");
    }
}

#[tokio::test]
async fn a_frozen_valkey_does_not_sign_the_owner_out() {
    let stack = real_stack().await;
    let cookie = signed_in(&stack).await;
    stack.valkey.pause().await.unwrap();

    let during = business(&stack, &cookie).await;
    stack.valkey.unpause().await.unwrap();

    let (status, body, waited) = during;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(waited < PATIENCE, "{waited:?}");
    assert!(recovered(&stack, &cookie).await);
}

async fn accounts(stack: &RealStack) -> u64 {
    pandu_infrastructure::db::entities::user::Entity::find()
        .count(&stack.database)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_frozen_postgres_answers_503_and_service_returns_when_it_does() {
    let stack = real_stack().await;
    let cookie = signed_in(&stack).await;
    let RealStack {
        _postgres: postgres,
        ..
    } = &stack;

    postgres.pause().await.unwrap();

    let during = business(&stack, &cookie).await;
    postgres.unpause().await.unwrap();

    assert_clean_503(during);
    assert!(recovered(&stack, &cookie).await);
    assert_eq!(accounts(&stack).await, 1);
}
