#![cfg(feature = "integration")]

#[path = "common/real_stack.rs"]
mod real_stack;
#[path = "common/session_store.rs"]
mod session_store;

use axum::http::StatusCode;
use pandu_application::auth::{DeliverNextEmailUseCase, Delivery, DeliveryPorts};
use pandu_domain::session::{SessionStore, SessionToken};
use pandu_infrastructure::auth::{OsTokenGenerator, SystemClock};
use pandu_infrastructure::db::repository::{
    SeaOrmEmailOutbox, SeaOrmPasswordResetRepository, SeaOrmUserRepository,
};
use pandu_testkit::FakeEmailSender;
use pandu_testkit::ORIGIN;
use pandu_testkit::recovery_world::token_in;
use real_stack::{RealStack, real_stack};
use sea_orm::{EntityTrait, PaginatorTrait};
use serde_json::{Value, json};
use session_store::session_store;

const PASSWORD: &str = "kata-sandi-panjang";
const NEW_PASSWORD: &str = "kata-sandi-yang-baru";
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

async fn deliver_pending(stack: &RealStack, mailer: &FakeEmailSender) {
    let delivery = DeliverNextEmailUseCase::new(
        DeliveryPorts {
            users: SeaOrmUserRepository::new(stack.database.clone()),
            resets: SeaOrmPasswordResetRepository::new(stack.database.clone()),
            outbox: SeaOrmEmailOutbox::new(stack.database.clone()),
            mailer: mailer.clone(),
            tokens: OsTokenGenerator,
            clock: SystemClock,
        },
        ORIGIN,
    );
    while delivery.execute().await.unwrap() != Delivery::Idle {}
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

async fn reset(stack: &RealStack, token: &str, password: &str) -> axum_test::TestResponse {
    stack
        .server
        .post("/api/auth/reset-password")
        .add_header("origin", ORIGIN)
        .json(&json!({"token": token, "password": password}))
        .await
}

#[tokio::test]
async fn register_forgot_reset_then_the_old_login_fails_and_the_new_one_works() {
    let mailer = FakeEmailSender::default();
    let stack = real_stack().await;
    let cookie = register(&stack, EMAIL, "Kopi Senja").await;
    let store = session_store(&stack).await;
    let session_token =
        SessionToken::parse(cookie.strip_prefix("pandu_session=").unwrap()).unwrap();
    assert!(store.find(&session_token).await.unwrap().is_some());
    stack
        .server
        .get("/api/auth/me")
        .add_header("cookie", cookie.clone())
        .await
        .assert_status_ok();

    forgot(&stack, EMAIL)
        .await
        .assert_status(StatusCode::ACCEPTED);
    deliver_pending(&stack, &mailer).await;
    let sent = mailer.sent();
    let token = token_in(&sent[0]);
    assert!(
        sent[0]
            .text
            .contains(&format!("{ORIGIN}/atur-ulang-kata-sandi#token="))
    );
    reset(&stack, token.expose(), NEW_PASSWORD)
        .await
        .assert_status(StatusCode::NO_CONTENT);
    assert!(store.find(&session_token).await.unwrap().is_none());

    assert_eq!(
        login(&stack, EMAIL, PASSWORD).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(login(&stack, EMAIL, NEW_PASSWORD).await, StatusCode::OK);
    stack
        .server
        .get("/api/auth/me")
        .add_header("cookie", cookie)
        .await
        .assert_status(StatusCode::UNAUTHORIZED);
    deliver_pending(&stack, &mailer).await;
    let notice = mailer.sent();
    assert_eq!(notice[1].subject, "Kata sandi PANDU-mu sudah diubah");
}

#[tokio::test]
async fn two_quick_requests_leave_exactly_one_working_token_and_it_works_once() {
    let mailer = FakeEmailSender::default();
    let stack = real_stack().await;
    register(&stack, EMAIL, "Kopi Senja").await;
    forgot(&stack, EMAIL).await;
    forgot(&stack, EMAIL).await;
    deliver_pending(&stack, &mailer).await;
    let sent = mailer.sent();
    let (first, second) = (token_in(&sent[0]), token_in(&sent[1]));

    let one = reset(&stack, first.expose(), NEW_PASSWORD).await;
    let two = reset(&stack, second.expose(), NEW_PASSWORD).await;

    let mut statuses = [one.status_code(), two.status_code()];
    statuses.sort();
    assert_eq!(
        statuses,
        [StatusCode::NO_CONTENT, StatusCode::UNPROCESSABLE_ENTITY]
    );
    let winner = if one.status_code() == StatusCode::NO_CONTENT {
        first
    } else {
        second
    };
    let again = reset(&stack, winner.expose(), "sandi-lain-lagi-panjang").await;
    again.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        again.json::<Value>()["errors"][0]["code"],
        "RESET_TOKEN_INVALID"
    );
    assert_eq!(login(&stack, EMAIL, NEW_PASSWORD).await, StatusCode::OK);
}

#[tokio::test]
async fn an_unknown_email_gets_the_same_202_and_no_row_is_created() {
    let mailer = FakeEmailSender::default();
    let stack = real_stack().await;
    register(&stack, EMAIL, "Kopi Senja").await;

    let known = forgot(&stack, EMAIL).await;
    let unknown = forgot(&stack, "tidak.ada@warung.id").await;
    deliver_pending(&stack, &mailer).await;

    assert_eq!(known.status_code(), unknown.status_code());
    assert_eq!(known.text(), unknown.text());
    assert_eq!(mailer.attempts(), 1);
    let rows = pandu_infrastructure::db::entities::password_reset::Entity::find()
        .count(&stack.database)
        .await
        .unwrap();
    assert_eq!(rows, 1);
}
