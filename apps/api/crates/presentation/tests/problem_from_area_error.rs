#[path = "common/fixture.rs"]
mod fixture;

use axum::http::StatusCode;
use fixture::fixture;
use pandu_application::area::{AreaError, InvalidInput};
use pandu_domain::StorageError;
use pandu_presentation::problem::{ApiError, FieldIssue};
use serde_json::Value;

fn invalid(location: &str, code: &str, detail: &str) -> ApiError {
    ApiError::invalid(FieldIssue::new(location, code, detail))
}

#[test]
fn an_unknown_profile_names_both_valid_choices() {
    for given in ["tea", "", "COFFEE", "☕"] {
        let error = ApiError::from(AreaError::from(InvalidInput::UnknownProfile(
            given.to_owned(),
        )));

        assert_eq!(
            error,
            invalid(
                "query.profile",
                "UNKNOWN_PROFILE",
                "Jenis usaha tidak dikenal. Pilih coffee atau eatery."
            )
        );
    }
}

#[test]
fn the_wrong_count_asks_for_two_to_three_areas_whatever_the_number() {
    for count in [0, 1, 4, 100, usize::MAX] {
        let error = ApiError::from(AreaError::from(InvalidInput::AreaCount(count)));

        assert_eq!(
            error,
            invalid(
                "query.ids",
                "AREA_COUNT",
                "Pilih 2 sampai 3 area untuk dibandingkan."
            )
        );
    }
}

#[test]
fn a_duplicate_area_asks_for_different_areas() {
    for id in [0, 5, i16::MAX, i16::MIN] {
        let error = ApiError::from(AreaError::from(InvalidInput::DuplicateArea(id)));

        assert_eq!(
            error,
            invalid(
                "query.ids",
                "DUPLICATE_AREA",
                "Satu area tidak bisa dipilih dua kali. Pilih area yang berbeda."
            )
        );
    }
}

#[test]
fn a_missing_area_keeps_only_its_number() {
    for id in [0, 7, i16::MAX, i16::MIN] {
        assert_eq!(
            ApiError::from(AreaError::NotFound(id)),
            ApiError::AreaNotFound(id)
        );
    }
}

#[test]
fn an_unreachable_store_is_unavailable() {
    let error = ApiError::from(AreaError::Infrastructure(StorageError::Unavailable));

    assert_eq!(error, ApiError::Unavailable);
}

#[test]
fn corrupt_data_is_internal_and_its_reason_is_dropped() {
    for reason in ["", "SELECT 1", "kolom password hilang", "😀"] {
        let error = ApiError::from(AreaError::Infrastructure(StorageError::Corrupt(
            reason.to_owned(),
        )));

        assert_eq!(error, ApiError::Internal);
    }
}

const BAIT: &str =
    "SELECT * FROM user WHERE password='hunter2' host=10.0.0.9 /var/lib/pg sqlx::Error";
const ENDPOINTS: [&str; 5] = [
    "/api/areas?profile=coffee",
    "/api/areas/10?profile=coffee",
    "/api/areas/compare?ids=1,2&profile=coffee",
    "/api/map/points",
    "/api/map/areas",
];

fn assert_generic_problem(body: &Value, status: StatusCode, code: &str, path: &str) {
    let mut members: Vec<&str> = body
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    members.sort_unstable();
    assert_eq!(
        members,
        ["code", "detail", "requestId", "status", "title", "type"],
        "{path}"
    );
    assert_eq!(body["status"], status.as_u16(), "{path}");
    assert_eq!(body["code"], code, "{path}");
    let text = body.to_string();
    for fragment in [
        "SELECT",
        "hunter2",
        "10.0.0.9",
        "/var/lib",
        "sqlx",
        "Corrupt",
        "penyimpanan tidak bisa dijangkau",
        "data tersimpan tidak valid",
    ] {
        assert!(!text.contains(fragment), "{path} leaked {fragment}");
    }
}

fn fail_everything(fakes: &fixture::Fakes, error: &StorageError) {
    fakes.0.fail_next_with(error.clone());
    fakes.2.fail_next_with(error.clone());
    fakes.3.fail_next_with(error.clone());
}

#[tokio::test]
async fn corrupt_text_never_reaches_a_500_on_any_endpoint() {
    for path in ENDPOINTS {
        let (server, fakes) = fixture(false);
        fail_everything(&fakes, &StorageError::Corrupt(BAIT.to_owned()));

        let response = server.get(path).await;

        response.assert_status(StatusCode::INTERNAL_SERVER_ERROR);
        response.assert_header("content-type", "application/problem+json");
        assert_generic_problem(
            &response.json::<Value>(),
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            path,
        );
        assert_eq!(
            response.json::<Value>()["detail"],
            "Terjadi masalah di sisi kami. Coba lagi nanti."
        );
    }
}

#[tokio::test]
async fn an_unreachable_store_is_the_same_generic_503_on_every_endpoint() {
    for path in ENDPOINTS {
        let (server, fakes) = fixture(false);
        fail_everything(&fakes, &StorageError::Unavailable);

        let response = server.get(path).await;

        response.assert_status(StatusCode::SERVICE_UNAVAILABLE);
        assert_generic_problem(
            &response.json::<Value>(),
            StatusCode::SERVICE_UNAVAILABLE,
            "UNAVAILABLE",
            path,
        );
        assert_eq!(
            response.json::<Value>()["detail"],
            "Data sedang tidak bisa dijangkau. Coba lagi sebentar lagi."
        );
    }
}

#[tokio::test]
async fn the_two_storage_variants_give_different_generic_answers() {
    let (unavailable, fakes) = fixture(false);
    fail_everything(&fakes, &StorageError::Unavailable);
    let (corrupt, other) = fixture(false);
    fail_everything(&other, &StorageError::Corrupt(String::new()));

    let first = unavailable.get("/api/map/points").await.status_code();
    let second = corrupt.get("/api/map/points").await.status_code();

    assert_ne!(first, second);
}
