#![cfg(feature = "integration")]

#[path = "common/real_stack.rs"]
mod real_stack;

use axum::http::StatusCode;
use pandu_testkit::ORIGIN;
use real_stack::{RealStack, real_stack};
use sea_orm::{EntityTrait, PaginatorTrait};
use serde_json::{Value, json};

const PASSWORD: &str = "kata-sandi-panjang";

fn registration(email: &str) -> Value {
    json!({
        "name": "Rani Lestari",
        "email": email,
        "password": PASSWORD,
        "businessName": "Kopi Senja"
    })
}

fn session_cookie(response: &axum_test::TestResponse) -> String {
    let line = response.header("set-cookie").to_str().unwrap().to_owned();
    line.split(';').next().unwrap().to_owned()
}

async fn register(stack: &RealStack, email: &str) -> String {
    let response = stack
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&registration(email))
        .await;
    response.assert_status(StatusCode::CREATED);
    session_cookie(&response)
}

#[tokio::test]
async fn five_wrong_passwords_lock_the_account_in_valkey_and_the_right_one_is_then_refused() {
    let stack = real_stack().await;
    register(&stack, "rani@kopisenja.id").await;
    for _ in 0..5 {
        stack
            .server
            .post("/api/auth/login")
            .add_header("origin", ORIGIN)
            .json(&json!({"email": "rani@kopisenja.id", "password": "salah-salah-salah"}))
            .await
            .assert_status(StatusCode::UNAUTHORIZED);
    }

    let locked = stack
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": "rani@kopisenja.id", "password": PASSWORD}))
        .await;

    locked.assert_status(StatusCode::TOO_MANY_REQUESTS);
    let wait: u64 = locked
        .header("retry-after")
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((50..=60).contains(&wait));
}

#[tokio::test]
async fn two_owners_never_see_each_others_business() {
    let stack = real_stack().await;
    let first = register(&stack, "rani@kopisenja.id").await;
    let second = register(&stack, "budi@warung.id").await;

    let mine = stack
        .server
        .get("/api/business")
        .add_header("cookie", first)
        .await
        .json::<Value>();
    let theirs = stack
        .server
        .get("/api/business")
        .add_header("cookie", second)
        .await
        .json::<Value>();

    assert_ne!(mine["data"]["id"], theirs["data"]["id"]);
}

#[tokio::test]
async fn a_valkey_that_stops_keeps_owners_signed_in_and_refuses_new_logins() {
    let stack = real_stack().await;
    let cookie = register(&stack, "rani@kopisenja.id").await;
    stack.valkey.stop().await.unwrap();

    let started = std::time::Instant::now();
    let me = stack
        .server
        .get("/api/auth/me")
        .add_header("cookie", cookie)
        .await;
    let login = stack
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": "rani@kopisenja.id", "password": PASSWORD}))
        .await;

    me.assert_status_ok();
    login.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    let users = pandu_infrastructure::db::entities::user::Entity::find()
        .count(&stack.database)
        .await
        .unwrap();
    assert_eq!(users, 1);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}
