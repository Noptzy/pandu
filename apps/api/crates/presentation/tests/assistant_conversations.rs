#[path = "common/signed.rs"]
mod signed;

use axum::http::StatusCode;
use pandu_testkit::auth_server::{AuthFixture, assistant_fixture, other_cookie, owner_cookie};
use serde_json::{Value, json};
use signed::signed;

const LIST: &str = "/api/assistant/conversations";
const COMPARE: &str = "Bandingkan Coblong, Lengkong, dan Sukajadi untuk kedai kopi";

async fn asked(fixture: &AuthFixture) -> String {
    signed(
        fixture.server.post("/api/assistant/messages"),
        owner_cookie(),
    )
    .json(&json!({ "message": COMPARE }))
    .await
    .assert_status_ok();
    let listed = signed(fixture.server.get(LIST), owner_cookie())
        .await
        .json::<Value>();
    listed["data"][0]["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn the_owner_lists_and_reopens_a_conversation_in_the_contract_shape() {
    let fixture = assistant_fixture();
    let id = asked(&fixture).await;

    let listed = signed(fixture.server.get(LIST), owner_cookie()).await;
    let opened = signed(fixture.server.get(&format!("{LIST}/{id}")), owner_cookie()).await;

    listed.assert_header("cache-control", "no-store");
    let first = listed.json::<Value>()["data"][0].clone();
    assert_eq!(first["title"], COMPARE);
    assert!(first["waiting"].is_boolean() && first["updatedAt"].is_string());
    opened.assert_status_ok();
    let turn = opened.json::<Value>()["data"][0].clone();
    assert_eq!(turn["question"], COMPARE);
    assert_eq!(turn["map"]["mode"], "kopi");
    assert_eq!(turn["map"]["compare"].as_array().unwrap().len(), 3);
    assert_eq!(turn["production"], json!([]));
    assert_eq!(turn["steps"][0]["status"], "done");
}

#[tokio::test]
async fn another_business_gets_an_empty_list_and_a_404() {
    let fixture = assistant_fixture();
    let id = asked(&fixture).await;

    let listed = signed(fixture.server.get(LIST), other_cookie()).await;
    let opened = signed(fixture.server.get(&format!("{LIST}/{id}")), other_cookie()).await;

    assert_eq!(listed.json::<Value>()["data"], json!([]));
    opened.assert_status(StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_broken_id_is_a_404_not_a_crash() {
    let fixture = assistant_fixture();

    for id in ["abc", "0", "%27--"] {
        let response = signed(fixture.server.get(&format!("{LIST}/{id}")), owner_cookie()).await;

        response.assert_status(StatusCode::NOT_FOUND);
    }
}
