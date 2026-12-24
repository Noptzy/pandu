#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use axum_test::TestResponse;
use pandu_testkit::auth_server::{AuthFixture, auth_fixture, owner_cookie};
use serde_json::{Value, json};
use signed::signed;

async fn add(fixture: &AuthFixture, body: &Value) -> TestResponse {
    signed(fixture.server.post("/api/watchlist"), owner_cookie())
        .json(body)
        .await
}

fn codes(problem: &Value) -> Vec<(String, String)> {
    problem["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| {
            (
                issue["location"].as_str().unwrap().to_owned(),
                issue["code"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn pair(location: &str, code: &str) -> (String, String) {
    (location.to_owned(), code.to_owned())
}

#[tokio::test]
async fn saving_an_area_answers_201_with_the_item() {
    let fixture = auth_fixture();

    let response = add(
        &fixture,
        &json!({"areaId": 2, "profile": "makan", "note": "  Dekat kampus  "}),
    )
    .await;

    response.assert_status(StatusCode::CREATED);
    let item = response.json::<Value>()["data"].clone();
    assert_eq!(item["areaId"], 2);
    assert_eq!(item["profile"], "makan");
    assert_eq!(item["note"], "Dekat kampus");
    assert_eq!(item["savedBy"], "owner");
    assert_eq!(item["savedByName"], "Rani Lestari");
}

#[tokio::test]
async fn the_same_area_and_profile_again_is_409_but_the_other_profile_is_fine() {
    let fixture = auth_fixture();

    let again = add(&fixture, &json!({"areaId": 1, "profile": "kopi"})).await;
    let other = add(&fixture, &json!({"areaId": 1, "profile": "makan"})).await;

    again.assert_status(StatusCode::CONFLICT);
    assert_eq!(
        codes(&again.json::<Value>()),
        [pair("body.areaId", "ALREADY_SAVED")]
    );
    other.assert_status(StatusCode::CREATED);
}

#[tokio::test]
async fn a_blank_note_is_stored_as_no_note() {
    let fixture = auth_fixture();

    let response = add(
        &fixture,
        &json!({"areaId": 4, "profile": "kopi", "note": "   "}),
    )
    .await;

    assert_eq!(response.json::<Value>()["data"]["note"], Value::Null);
}

#[tokio::test]
async fn every_wrong_field_is_reported_at_once() {
    let fixture = auth_fixture();

    let response = add(
        &fixture,
        &json!({"profile": "es krim", "note": "a".repeat(201)}),
    )
    .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let found = codes(&response.json::<Value>());
    assert!(found.contains(&pair("body.areaId", "AREA_UNKNOWN")));
    assert!(found.contains(&pair("body.profile", "UNKNOWN_PROFILE")));
    assert!(found.contains(&pair("body.note", "NOTE_TOO_LONG")));
}

#[tokio::test]
async fn areas_that_do_not_exist_and_control_characters_are_refused() {
    let fixture = auth_fixture();

    for area in [0, 31, -5, 100_000] {
        let response = add(&fixture, &json!({"areaId": area, "profile": "kopi"})).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            codes(&response.json::<Value>()),
            [pair("body.areaId", "AREA_UNKNOWN")],
            "{area}"
        );
    }
    let response = add(
        &fixture,
        &json!({"areaId": 5, "profile": "kopi", "note": "a\u{0000}b"}),
    )
    .await;
    assert_eq!(
        codes(&response.json::<Value>()),
        [pair("body.note", "NOTE_INVALID")]
    );
    assert_eq!(fixture.decisions.watchlist.items().len(), 1);
}

#[tokio::test]
async fn a_body_that_is_not_json_is_400() {
    let fixture = auth_fixture();

    let response = signed(fixture.server.post("/api/watchlist"), owner_cookie())
        .text("{")
        .content_type("application/json")
        .await;

    response.assert_status(StatusCode::BAD_REQUEST);
}
