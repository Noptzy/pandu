use axum::http::StatusCode;
use pandu_domain::business::BusinessWriteError;
use pandu_testkit::auth_server::{ORIGIN, auth_fixture, owner_cookie};
use serde_json::{Value, json};

fn answers() -> Value {
    json!({
        "name": "Kopi Senja Baru",
        "stage": "jalan",
        "areaId": 12,
        "fnbType": "kopi",
        "customers": ["mahasiswa", "pekerja_kantor"],
        "priceRange": "menengah"
    })
}

#[tokio::test]
async fn every_wrong_answer_is_listed_by_field() {
    let fixture = auth_fixture();
    let payload = json!({
        "name": "K",
        "stage": "tidak-ada",
        "areaId": -1,
        "fnbType": "alien",
        "customers": ["mahasiswa", "alien"],
        "priceRange": ""
    });

    let response = fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&payload)
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    let found: Vec<(String, String)> = response.json::<Value>()["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| {
            (
                issue["location"].as_str().unwrap().to_owned(),
                issue["code"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("body.name", "NAME_TOO_SHORT"),
            ("body.stage", "STAGE_UNKNOWN"),
            ("body.areaId", "AREA_UNKNOWN"),
            ("body.fnbType", "FNB_TYPE_UNKNOWN"),
            ("body.customers", "CUSTOMER_UNKNOWN"),
            ("body.priceRange", "PRICE_RANGE_UNKNOWN"),
        ]
        .map(|(location, code)| (location.to_owned(), code.to_owned()))
    );
}

#[tokio::test]
async fn the_area_rule_follows_the_stage() {
    for (stage, area, code) in [
        ("jalan", Value::Null, "AREA_REQUIRED"),
        ("cabang", Value::Null, "AREA_REQUIRED"),
        ("baru", json!(3), "AREA_NOT_ALLOWED"),
    ] {
        let mut payload = answers();
        payload["stage"] = json!(stage);
        payload["areaId"] = area;

        let response = auth_fixture()
            .server
            .put("/api/business")
            .add_header("origin", ORIGIN)
            .add_header("cookie", owner_cookie())
            .json(&payload)
            .await;

        response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            response.json::<Value>()["errors"][0]["code"],
            code,
            "{stage}"
        );
    }
}

#[tokio::test]
async fn an_area_that_does_not_exist_is_a_422_on_the_area_field() {
    let fixture = auth_fixture();
    fixture
        .ports
        .users
        .fail_next_update_with(BusinessWriteError::UnknownArea);

    let response = fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&answers())
        .await;

    response.assert_status(StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json::<Value>()["errors"][0]["location"],
        "body.areaId"
    );
}

#[tokio::test]
async fn bodies_that_cannot_be_read_get_problem_responses_not_plain_text() {
    let fixture = auth_fixture();
    let cases = [
        ("{ bukan json", StatusCode::BAD_REQUEST),
        ("", StatusCode::BAD_REQUEST),
        (r#"{"name": 5}"#, StatusCode::UNPROCESSABLE_ENTITY),
        (
            r#"{"name":"Kopi","areaId":"12"}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            r#"{"areaId": 99999999999}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        ("[1,2,3]", StatusCode::UNPROCESSABLE_ENTITY),
        ("null", StatusCode::UNPROCESSABLE_ENTITY),
    ];

    for (body, status) in cases {
        let response = fixture
            .server
            .put("/api/business")
            .add_header("origin", ORIGIN)
            .add_header("cookie", owner_cookie())
            .content_type("application/json")
            .bytes(body.as_bytes().to_vec().into())
            .await;

        response.assert_status(status);
        response.assert_header("content-type", "application/problem+json");
    }
}

#[tokio::test]
async fn a_body_over_one_megabyte_is_a_413_problem() {
    let fixture = auth_fixture();
    let mut payload = answers();
    payload["name"] = Value::String("k".repeat(1_100_000));

    let response = fixture
        .server
        .put("/api/business")
        .add_header("origin", ORIGIN)
        .add_header("cookie", owner_cookie())
        .json(&payload)
        .await;

    response.assert_status(StatusCode::PAYLOAD_TOO_LARGE);
    response.assert_header("content-type", "application/problem+json");
}
