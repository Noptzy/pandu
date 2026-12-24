#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use pandu_domain::StorageError;
use serde_json::{Value, json};

async fn get(path_and_query: &str) -> (StatusCode, Value) {
    let response = fixture(true)
        .0
        .get(&format!("/api/areas/{path_and_query}"))
        .await;
    (response.status_code(), response.json::<Value>())
}

fn expected_factor(
    key: &str,
    code: &str,
    label: &str,
    value: u64,
    weight: u64,
    points: f64,
) -> Value {
    json!({
        "key": key, "code": code, "label": label,
        "value": value, "weight": weight, "contribution": points
    })
}

#[tokio::test]
async fn returns_the_full_detail_with_six_factors_weights_and_contributions() {
    let (status, body) = get("10?profile=coffee").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["data"],
        json!({
            "id": 10,
            "name": "Area 10",
            "score": 46,
            "rank": 21,
            "scoreClass": 1,
            "verdict": "not_promising",
            "verdictLabel": "Kurang potensial",
            "densityPerKm2": 12,
            "densityRank": 21,
            "population": 10_000,
            "areaKm2": 1.0,
            "counts": { "cafe": 10, "restaurant": 1, "snack": 1, "total": 12 },
            "confidence": "Tinggi",
            "factors": [
                expected_factor("demand", "D", "Permintaan", 30, 20, 6.0),
                expected_factor("fit", "F", "Kecocokan pelanggan", 50, 20, 10.0),
                expected_factor("purchasing", "P", "Daya beli", 50, 10, 5.0),
                expected_factor("competition", "K", "Persaingan", 50, 20, 10.0),
                expected_factor("access", "A", "Akses", 50, 15, 7.5),
                expected_factor("attractors", "G", "Penarik keramaian", 50, 15, 7.5)
            ],
            "competitors": 10,
            "competitorsCertain": 6,
            "potentialCustomers": 5_000,
            "reasons": ["alasan"],
            "risks": ["risiko"]
        })
    );
    assert_eq!(body.as_object().unwrap().len(), 1);
}

#[tokio::test]
async fn contributions_add_up_to_the_score_for_every_area() {
    let server = fixture(true).0;

    for id in 1..=30 {
        let body = server
            .get(&format!("/api/areas/{id}?profile=coffee"))
            .await
            .json::<Value>();
        let total: f64 = body["data"]["factors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|factor| factor["contribution"].as_f64().unwrap())
            .sum();
        let score = body["data"]["score"].as_f64().unwrap();
        assert!(
            (total - score).abs() <= 0.5,
            "area {id}: {total} vs {score}"
        );
    }
}

#[tokio::test]
async fn the_eatery_profile_is_served_too() {
    let (status, body) = get("30?profile=eatery").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["rank"], 1);
}

#[tokio::test]
async fn ids_with_leading_zeros_name_the_same_area() {
    let (status, body) = get("010?profile=coffee").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["id"], 10);
}

#[tokio::test]
async fn an_id_that_does_not_exist_is_a_404_problem_in_indonesian() {
    for id in ["0", "31", "999", "32767"] {
        let (status, body) = get(&format!("{id}?profile=coffee")).await;

        assert_eq!(status, StatusCode::NOT_FOUND, "{id}");
        assert_eq!(body["code"], "NOT_FOUND", "{id}");
        assert_eq!(
            body["detail"],
            format!("Area dengan nomor {id} tidak ditemukan. Pilih area dari daftar.")
        );
        assert!(body.get("errors").is_none());
    }
}

#[tokio::test]
async fn an_empty_id_or_a_trailing_slash_is_not_this_route() {
    let server = fixture(true).0;

    for path in [
        "/api/areas/10/?profile=coffee",
        "/api/areas/10/extra?profile=coffee",
    ] {
        let response = server.get(path).await;
        response.assert_status(StatusCode::NOT_FOUND);
        response.assert_header("content-type", "application/problem+json");
    }
}

#[tokio::test]
async fn other_methods_are_not_allowed() {
    let server = fixture(true).0;

    for response in [
        server.post("/api/areas/10?profile=coffee").await,
        server.put("/api/areas/10?profile=coffee").await,
        server.patch("/api/areas/10?profile=coffee").await,
        server.delete("/api/areas/10?profile=coffee").await,
    ] {
        response.assert_status(StatusCode::METHOD_NOT_ALLOWED);
    }
}

#[tokio::test]
async fn the_second_request_is_served_from_the_cache() {
    let (server, (areas, ..)) = fixture(true);

    server
        .get("/api/areas/10?profile=coffee")
        .await
        .assert_status_ok();
    server
        .get("/api/areas/11?profile=coffee")
        .await
        .assert_status_ok();

    assert_eq!(areas.list_calls(), 1);
}

#[tokio::test]
async fn store_failures_never_leak_their_text() {
    let (server, (areas, ..)) = fixture(true);
    areas.fail_next_with(StorageError::Unavailable);
    let unavailable = server.get("/api/areas/10?profile=coffee").await;
    unavailable.assert_status(StatusCode::SERVICE_UNAVAILABLE);

    areas.fail_next_with(StorageError::Corrupt(
        "pg_hba.conf host=10.0.0.5".to_owned(),
    ));
    let corrupt = server.get("/api/areas/10?profile=coffee").await;
    corrupt.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!corrupt.text().contains("pg_hba") && !corrupt.text().contains("10.0.0.5"));
}
