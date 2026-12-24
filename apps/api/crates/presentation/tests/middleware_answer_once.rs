#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use axum_test::TestResponse;
use kitchen_write::write;
use pandu_domain::StorageError;
use pandu_presentation::middleware::IDEMPOTENCY_KEY_HEADER;
use pandu_testkit::auth_server::{AuthFixture, ORIGIN, auth_fixture, other_cookie};
use serde_json::{Value, json};

const KEY: &str = "0197f3a0-0000-7000-8000-000000000001";
const ANOTHER_KEY: &str = "0197f3a0-0000-7000-8000-000000000002";

fn menu(name: &str) -> Value {
    json!({"name": name, "price": 12_000, "cost": 4_000, "stock": 0, "shelfLifeDays": 1})
}

async fn create(fixture: &AuthFixture, key: &str, body: &Value) -> TestResponse {
    write(fixture.server.post("/api/menu"))
        .add_header(IDEMPOTENCY_KEY_HEADER, key)
        .json(body)
        .await
}

fn code(response: &TestResponse) -> String {
    let body = response.json::<Value>();
    body["errors"][0]["code"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn the_same_request_twice_is_saved_once_and_answered_the_same() {
    let fixture = auth_fixture();
    let before = fixture.kitchen.store.menu_items().len();

    let first = create(&fixture, KEY, &menu("Teh Tarik")).await;
    let second = create(&fixture, KEY, &menu("Teh Tarik")).await;

    first.assert_status(StatusCode::CREATED);
    second.assert_status(StatusCode::CREATED);
    second.assert_header("content-type", "application/json");
    second.assert_header("cache-control", "no-store");
    assert_eq!(first.text(), second.text());
    assert_eq!(fixture.kitchen.store.menu_items().len(), before + 1);
}

#[tokio::test]
async fn two_keys_are_two_requests() {
    let fixture = auth_fixture();
    let before = fixture.kitchen.store.menu_items().len();

    create(&fixture, KEY, &menu("Teh Tarik")).await;
    create(&fixture, ANOTHER_KEY, &menu("Kopi Susu")).await;

    assert_eq!(fixture.kitchen.store.menu_items().len(), before + 2);
}

#[tokio::test]
async fn one_key_for_another_body_or_route_is_a_conflict_that_saves_nothing() {
    let fixture = auth_fixture();
    create(&fixture, KEY, &menu("Teh Tarik")).await;
    let before = fixture.kitchen.store.menu_items().len();

    let other_body = create(&fixture, KEY, &menu("Kopi Susu")).await;
    let other_route = write(fixture.server.post("/api/production/plan"))
        .add_header(IDEMPOTENCY_KEY_HEADER, KEY)
        .await;

    for response in [other_body, other_route] {
        response.assert_status(StatusCode::CONFLICT);
        assert_eq!(code(&response), "IDEMPOTENCY_KEY_REUSED");
    }
    assert_eq!(fixture.kitchen.store.menu_items().len(), before);
}

#[tokio::test]
async fn a_refused_form_may_be_corrected_and_sent_with_the_same_key() {
    let fixture = auth_fixture();

    let refused = create(&fixture, KEY, &menu("")).await;
    let corrected = create(&fixture, KEY, &menu("Teh Tarik")).await;

    refused.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    corrected.assert_status(StatusCode::CREATED);
}

#[tokio::test]
async fn a_request_that_failed_on_storage_may_be_tried_again_with_the_same_key() {
    let fixture = auth_fixture();
    fixture
        .decisions
        .watchlist
        .fail_next_with(StorageError::Unavailable);
    let save = || {
        write(fixture.server.post("/api/watchlist"))
            .add_header(IDEMPOTENCY_KEY_HEADER, KEY)
            .json(&json!({"areaId": 1, "profile": "makan"}))
    };

    let failed = save().await;
    let retried = save().await;

    failed.assert_status(StatusCode::SERVICE_UNAVAILABLE);
    retried.assert_status(StatusCode::CREATED);
}

#[tokio::test]
async fn a_key_that_is_not_a_uuid_is_refused_before_anything_runs() {
    let fixture = auth_fixture();
    let before = fixture.kitchen.store.menu_items().len();

    for key in ["", "abc", "0197f3a0-0000-7000-8000-00000000000g"] {
        let response = create(&fixture, key, &menu("Teh Tarik")).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(code(&response), "IDEMPOTENCY_KEY_INVALID", "{key:?}");
    }
    assert_eq!(fixture.kitchen.store.menu_items().len(), before);
}

#[tokio::test]
async fn owners_never_receive_each_others_answers() {
    let fixture = auth_fixture();
    let mine = create(&fixture, KEY, &menu("Teh Tarik")).await;

    let theirs = fixture
        .server
        .post("/api/menu")
        .add_header("cookie", other_cookie())
        .add_header("origin", ORIGIN)
        .add_header(IDEMPOTENCY_KEY_HEADER, KEY)
        .json(&menu("Teh Tarik"))
        .await;

    theirs.assert_status(StatusCode::CREATED);
    assert_ne!(
        mine.json::<Value>()["data"]["id"],
        theirs.json::<Value>()["data"]["id"]
    );
}

#[tokio::test]
async fn reading_ignores_the_key() {
    let fixture = auth_fixture();

    for _ in 0..2 {
        let response = write(fixture.server.get("/api/menu"))
            .add_header(IDEMPOTENCY_KEY_HEADER, "bukan-uuid")
            .await;
        response.assert_status_ok();
    }
}

#[tokio::test]
async fn a_body_over_the_limit_is_still_413() {
    let fixture = auth_fixture();

    let response = create(&fixture, KEY, &menu(&"x".repeat(1_100_000))).await;

    response.assert_status(StatusCode::PAYLOAD_TOO_LARGE);
}
