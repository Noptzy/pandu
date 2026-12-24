#[path = "common/kitchen_write.rs"]
mod kitchen_write;

use axum::http::StatusCode;
use kitchen_write::write;
use pandu_testkit::auth_server::auth_fixture;
use serde_json::{Value, json};

const URL: &str = "/api/production/weights";

#[tokio::test]
async fn a_preset_and_own_weights_are_saved_and_answered() {
    let fixture = auth_fixture();
    let own = json!({"jual": 100, "margin": 0, "tumbuh": 0, "putar": 0, "biaya": 0, "basi": 0});

    let preset = write(fixture.server.put(URL))
        .json(&json!({"preset": "modal"}))
        .await;
    let custom = write(fixture.server.put(URL))
        .json(&json!({"weights": own}))
        .await;

    preset.assert_status_ok();
    assert_eq!(preset.json::<Value>()["data"]["preset"], "modal");
    assert_eq!(custom.json::<Value>()["data"]["preset"], "custom");
    assert_eq!(custom.json::<Value>()["data"]["weights"], own);
}

#[tokio::test]
async fn a_wrong_total_or_a_missing_share_is_explained() {
    let fixture = auth_fixture();

    for (body, location, code) in [
        (
            json!({"weights": {"jual": 90, "margin": 0, "tumbuh": 0, "putar": 0,
                               "biaya": 0, "basi": 0}}),
            "body.weights",
            "WEIGHT_TOTAL_INVALID",
        ),
        (
            json!({"weights": {"jual": 100}}),
            "body.weights.margin",
            "WEIGHT_REQUIRED",
        ),
        (json!({"preset": "laris"}), "body.preset", "PRESET_UNKNOWN"),
        (json!({}), "body.preset", "WEIGHTS_SELECTION"),
    ] {
        let response = write(fixture.server.put(URL)).json(&body).await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        let error = response.json::<Value>()["errors"][0].clone();
        assert_eq!(
            (&error["location"], &error["code"]),
            (&json!(location), &json!(code))
        );
    }
}
