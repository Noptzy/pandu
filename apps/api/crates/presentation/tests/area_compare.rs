#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use pandu_domain::StorageError;
use pandu_domain::area::Profile;
use pandu_testkit::area_record;
use serde_json::{Value, json};

async fn compare(query: &str) -> (StatusCode, Value) {
    let response = fixture(true)
        .0
        .get(&format!("/api/areas/compare{query}"))
        .await;
    (response.status_code(), response.json::<Value>())
}

#[tokio::test]
async fn compares_three_areas_with_the_winner_and_a_sentence() {
    let (status, body) = compare("?ids=30,10,1&profile=coffee").await;

    assert_eq!(status, StatusCode::OK);
    let data = &body["data"];
    assert_eq!(data["profile"], "coffee");
    assert_eq!(
        data["winner"],
        json!({ "id": 30, "name": "Area 30", "score": 58 })
    );
    assert_eq!(
        data["strongest"],
        json!({ "key": "demand", "code": "D", "label": "Permintaan", "value": 90 })
    );
    assert_eq!(
        data["weakest"],
        json!({ "key": "fit", "code": "F", "label": "Kecocokan pelanggan", "value": 50 })
    );
    assert_eq!(
        data["summary"],
        "Area 30 unggul dengan skor 58. Paling kuat di permintaan (90), paling lemah di kecocokan pelanggan (50)."
    );
}

#[tokio::test]
async fn the_areas_come_back_in_the_requested_order_with_full_details() {
    let (_, body) = compare("?ids=30,10,1&profile=coffee").await;

    let areas = body["data"]["areas"].as_array().unwrap();
    let ids: Vec<u64> = areas
        .iter()
        .map(|area| area["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, [30, 10, 1]);
    assert_eq!(areas[1]["factors"].as_array().unwrap().len(), 6);
    assert_eq!(areas[1]["factors"][0]["weight"], 20);
    assert_eq!(areas[1]["score"], 46);
    assert_eq!(areas[1]["reasons"], json!(["alasan"]));
}

#[tokio::test]
async fn two_areas_are_enough_and_the_order_does_not_change_the_winner() {
    let (_, first) = compare("?ids=1,30&profile=eatery").await;
    let (_, second) = compare("?ids=30,1&profile=eatery").await;

    assert_eq!(first["data"]["winner"]["id"], 30);
    assert_eq!(second["data"]["winner"]["id"], 30);
    assert_eq!(first["data"]["profile"], "eatery");
}

#[tokio::test]
async fn a_tie_goes_to_the_area_listed_first() {
    let (server, (areas, ..)) = fixture(true);
    let _ = areas.with_records(
        Profile::Coffee,
        vec![
            area_record(1, "Alfa", [500_000; 6]),
            area_record(2, "Beta", [500_000; 6]),
        ],
    );

    let first = server
        .get("/api/areas/compare?ids=1,2&profile=coffee")
        .await;
    let second = server
        .get("/api/areas/compare?ids=2,1&profile=coffee")
        .await;

    assert_eq!(first.json::<Value>()["data"]["winner"]["name"], "Alfa");
    assert_eq!(second.json::<Value>()["data"]["winner"]["name"], "Beta");
}

#[tokio::test]
async fn an_encoded_comma_and_spaces_around_ids_are_accepted() {
    for query in [
        "?ids=1%2C2&profile=coffee",
        "?ids=1,%202&profile=coffee",
        "?ids=%201,2%20&profile=coffee",
    ] {
        let (status, _) = compare(query).await;
        assert_eq!(status, StatusCode::OK, "{query}");
    }
}

#[tokio::test]
async fn a_well_formed_id_that_does_not_exist_is_a_404() {
    let (status, body) = compare("?ids=1,99&profile=coffee").await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "NOT_FOUND");
    assert_eq!(
        body["detail"],
        "Area dengan nomor 99 tidak ditemukan. Pilih area dari daftar."
    );
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let server = fixture(true).0;

    for response in [
        server
            .post("/api/areas/compare?ids=1,2&profile=coffee")
            .await,
        server
            .delete("/api/areas/compare?ids=1,2&profile=coffee")
            .await,
    ] {
        response.assert_status(StatusCode::METHOD_NOT_ALLOWED);
    }
}

#[tokio::test]
async fn compare_is_not_mistaken_for_an_area_id() {
    let response = fixture(true)
        .0
        .get("/api/areas/compare?profile=coffee")
        .await;

    assert_eq!(
        response.json::<Value>()["errors"][0]["location"],
        "query.ids"
    );
}

#[tokio::test]
async fn store_failures_are_503_or_500_without_their_text() {
    let (server, (areas, ..)) = fixture(true);
    areas.fail_next_with(StorageError::Unavailable);
    server
        .get("/api/areas/compare?ids=1,2&profile=coffee")
        .await
        .assert_status(StatusCode::SERVICE_UNAVAILABLE);

    areas.fail_next_with(StorageError::Corrupt("kolom rahasia".to_owned()));
    let corrupt = server
        .get("/api/areas/compare?ids=1,2&profile=coffee")
        .await;
    corrupt.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!corrupt.text().contains("rahasia"));
}
