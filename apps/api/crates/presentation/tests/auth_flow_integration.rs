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
async fn register_then_me_then_logout_then_me_is_401() {
    let stack = real_stack().await;

    let cookie = register(&stack, "rani@kopisenja.id").await;
    let store = session_store(&stack).await;
    let token = SessionToken::parse(cookie.strip_prefix("pandu_session=").unwrap()).unwrap();
    assert!(store.find(&token).await.unwrap().is_some());
    let me = stack
        .server
        .get("/api/auth/me")
        .add_header("cookie", cookie.clone())
        .await;
    me.assert_status_ok();
    let body = me.json::<Value>();
    assert_eq!(body["data"]["user"]["firstName"], "Rani");
    assert_eq!(body["data"]["business"]["name"], "Kopi Senja");
    assert_eq!(body["data"]["onboarded"], false);

    stack
        .server
        .post("/api/auth/logout")
        .add_header("origin", ORIGIN)
        .add_header("cookie", cookie.clone())
        .content_type("application/json")
        .await
        .assert_status(StatusCode::NO_CONTENT);

    assert!(store.find(&token).await.unwrap().is_none());
    stack
        .server
        .get("/api/auth/me")
        .add_header("cookie", cookie)
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_welcome_answers_are_saved_against_a_real_area_and_survive_a_new_login() {
    let stack = real_stack().await;
    let cookie = register(&stack, "rani@kopisenja.id").await;
    let answers = json!({
        "name": "Kopi Senja",
        "stage": "jalan",
        "areaId": 15,
        "fnbType": "kopi",
        "customers": ["mahasiswa", "keluarga"],
        "priceRange": "menengah"
    });

    stack
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", cookie.clone())
        .json(&answers)
        .await
        .assert_status_ok();
    let login = stack
        .server
        .post("/api/auth/login")
        .add_header("origin", ORIGIN)
        .json(&json!({"email": "RANI@kopisenja.id", "password": PASSWORD}))
        .await;

    login.assert_status_ok();
    assert_eq!(login.json::<Value>()["data"]["onboarded"], true);
    let business = stack
        .server
        .get("/api/business")
        .add_header("cookie", session_cookie(&login))
        .await
        .json::<Value>();
    assert_eq!(business["data"]["areaId"], 15);
    assert_eq!(
        business["data"]["customers"],
        json!(["mahasiswa", "keluarga"])
    );
}

#[tokio::test]
async fn an_area_that_is_not_in_the_database_is_refused_with_422() {
    let stack = real_stack().await;
    let cookie = register(&stack, "rani@kopisenja.id").await;

    let response = stack
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", cookie)
        .json(&json!({
            "name": "Kopi Senja",
            "stage": "jalan",
            "areaId": 30,
            "fnbType": "kopi",
            "customers": [],
            "priceRange": "menengah"
        }))
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json::<Value>()["errors"][0]["code"],
        "AREA_UNKNOWN"
    );
}

#[tokio::test]
async fn a_second_registration_with_the_same_email_is_409_and_adds_nothing() {
    let stack = real_stack().await;
    register(&stack, "rani@kopisenja.id").await;

    let again = stack
        .server
        .post("/api/auth/register")
        .add_header("origin", ORIGIN)
        .json(&registration("RANI@KOPISENJA.ID"))
        .await;

    again.assert_status(StatusCode::CONFLICT);
    let users = pandu_infrastructure::db::entities::user::Entity::find()
        .count(&stack.database)
        .await
        .unwrap();
    assert_eq!(users, 1);
}
