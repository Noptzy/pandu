#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use serde_json::Value;

async fn compare(query: &str) -> (StatusCode, Value) {
    let response = fixture(true)
        .0
        .get(&format!("/api/areas/compare{query}"))
        .await;
    (response.status_code(), response.json::<Value>())
}

fn codes(body: &Value) -> Vec<String> {
    body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["code"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn the_wrong_number_of_areas_is_a_422_with_a_friendly_reason() {
    for ids in ["", "1", "1,2,3,4", "1,2,3,4,5,6,7,8,9"] {
        let (status, body) = compare(&format!("?ids={ids}&profile=coffee")).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{ids:?}");
        assert_eq!(codes(&body), ["AREA_COUNT"], "{ids:?}");
        assert_eq!(body["errors"][0]["location"], "query.ids");
        assert_eq!(body["detail"], "Pilih 2 sampai 3 area untuk dibandingkan.");
    }
}

#[tokio::test]
async fn thousands_of_ids_are_rejected_by_count_not_processed() {
    let ids = vec!["1"; 4_000].join(",");

    let (status, body) = compare(&format!("?ids={ids}&profile=coffee")).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(codes(&body), ["AREA_COUNT"]);
}

#[tokio::test]
async fn duplicate_ids_are_a_422() {
    for ids in ["1,1", "1,2,1", "5,5,5", "07,7"] {
        let (status, body) = compare(&format!("?ids={ids}&profile=coffee")).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{ids}");
        assert_eq!(codes(&body), ["DUPLICATE_AREA"], "{ids}");
    }
}

#[tokio::test]
async fn ids_that_are_not_numbers_are_a_422() {
    for ids in [
        "1,abc",
        "a,b",
        "1,,2",
        ",1,2",
        "1,2,",
        "1;2",
        "1%202",
        "1.5,2",
        "%E2%98%95,2",
    ] {
        let (status, body) = compare(&format!("?ids={ids}&profile=coffee")).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{ids}");
        assert_eq!(codes(&body), ["INVALID_ID"], "{ids}");
        assert_eq!(body["errors"][0]["location"], "query.ids");
    }
}

#[tokio::test]
async fn negative_and_huge_ids_are_a_422_out_of_range() {
    for ids in ["-1,2", "1,32768", "1,99999999999999999999999", "-32769,1"] {
        let (status, body) = compare(&format!("?ids={ids}&profile=coffee")).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{ids}");
        assert_eq!(codes(&body), ["ID_OUT_OF_RANGE"], "{ids}");
    }
}

#[tokio::test]
async fn missing_ids_and_profile_are_reported_together() {
    let (status, body) = compare("").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(codes(&body), ["REQUIRED", "REQUIRED"]);
    let locations: Vec<&str> = body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|issue| issue["location"].as_str().unwrap())
        .collect();
    assert_eq!(locations, ["query.ids", "query.profile"]);
    assert_eq!(
        body["detail"],
        "Beberapa isian belum benar. Periksa daftar di bawah lalu coba lagi."
    );
}

#[tokio::test]
async fn bad_ids_and_a_missing_profile_are_reported_together() {
    let (_, body) = compare("?ids=abc").await;

    assert_eq!(codes(&body), ["INVALID_ID", "REQUIRED"]);
}

#[tokio::test]
async fn an_unknown_profile_is_a_422_on_query_profile() {
    let (status, body) = compare("?ids=1,2&profile=tea").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(codes(&body), ["UNKNOWN_PROFILE"]);
    assert_eq!(body["errors"][0]["location"], "query.profile");
}

#[tokio::test]
async fn a_repeated_ids_parameter_is_a_422() {
    let (status, body) = compare("?ids=1,2&ids=3,4&profile=coffee").await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(codes(&body), ["INVALID_QUERY"]);
}
