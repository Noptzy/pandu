#![cfg(feature = "integration")]

#[path = "common/real_stack.rs"]
mod real_stack;
#[path = "common/session_store.rs"]
mod session_store;

use axum::http::StatusCode;
use pandu_domain::session::{SessionStore, SessionToken};
use pandu_testkit::ORIGIN;
use real_stack::{RealStack, real_stack};
use sea_orm::{EntityTrait, PaginatorTrait};
use serde_json::{Value, json};
use session_store::session_store;

const PASSWORD: &str = "kata-sandi-panjang";
const EMAIL: &str = "rani@kopisenja.id";

async fn register(stack: &RealStack, email: &str, business: &str) -> String {
    let response = stack
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&json!({
            "name": "Rani Lestari",
            "email": email,
            "password": PASSWORD,
            "businessName": business
        }))
        .await;
    response.assert_status(StatusCode::CREATED);
    let line = response.header("set-cookie").to_str().unwrap().to_owned();
    line.split(';').next().unwrap().to_owned()
}

async fn login(stack: &RealStack, email: &str, password: &str) -> StatusCode {
    stack
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": email, "password": password}))
        .await
        .status_code()
}

async fn forgot(stack: &RealStack, email: &str) -> axum_test::TestResponse {
    stack
        .server
        .post("/api/auth/forgot-password")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": email}))
        .await
}
#[tokio::test]
async fn deleting_the_business_removes_the_owner_and_everything_but_leaves_the_other_owner() {
    let stack = real_stack().await;
    let mine = register(&stack, EMAIL, "Kopi Senja").await;
    let store = session_store(&stack).await;
    let token = SessionToken::parse(mine.strip_prefix("pandu_session=").unwrap()).unwrap();
    assert!(store.find(&token).await.unwrap().is_some());
    let theirs = register(&stack, "budi@warung.id", "Warung Budi").await;
    forgot(&stack, EMAIL).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    let wrong = stack
        .server
        .delete("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", mine.clone())
        .json(&json!({"confirmName": "kopi senja"}))
        .await;
    let right = stack
        .server
        .delete("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", mine.clone())
        .json(&json!({"confirmName": "  Kopi Senja "}))
        .await;

    wrong.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    right.assert_status(StatusCode::NO_CONTENT);
    assert!(
        right
            .header("set-cookie")
            .to_str()
            .unwrap()
            .contains("Max-Age=0")
    );
    assert_eq!(
        login(&stack, EMAIL, PASSWORD).await,
        StatusCode::UNAUTHORIZED
    );
    stack
        .server
        .get("/api/business")
        .add_header("cookie", mine)
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
    assert!(store.find(&token).await.unwrap().is_none());
    let other = stack
        .server
        .get("/api/business")
        .add_header("cookie", theirs)
        .await;
    other.assert_status_ok();
    assert_eq!(other.json::<Value>()["data"]["name"], "Warung Budi");
    let users = pandu_infrastructure::db::entities::user::Entity::find()
        .count(&stack.database)
        .await
        .unwrap();
    let businesses = pandu_infrastructure::db::entities::business::Entity::find()
        .count(&stack.database)
        .await
        .unwrap();
    let resets = pandu_infrastructure::db::entities::password_reset::Entity::find()
        .count(&stack.database)
        .await
        .unwrap();
    assert_eq!((users, businesses, resets), (1, 1, 0));
}
