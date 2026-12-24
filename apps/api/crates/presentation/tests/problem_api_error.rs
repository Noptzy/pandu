use axum::{
    body::to_bytes,
    http::{StatusCode, header::CONTENT_TYPE},
    response::IntoResponse,
};
use pandu_presentation::problem::{ApiError, ErrorCode, FieldIssue};
use serde_json::{Value, json};

async fn render(error: ApiError) -> (StatusCode, String, Value) {
    let response = error.into_response();
    let status = response.status();
    let content_type = response.headers()[CONTENT_TYPE]
        .to_str()
        .unwrap()
        .to_owned();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        content_type,
        serde_json::from_slice(&bytes).unwrap(),
    )
}

fn issue(code: &str) -> FieldIssue {
    FieldIssue::new("query.profile", code, format!("alasan {code}"))
}

#[test]
fn every_variant_has_one_status_and_one_code() {
    let table = [
        (
            ApiError::invalid(issue("A")),
            422,
            ErrorCode::ValidationFailed,
        ),
        (ApiError::AreaNotFound(3), 404, ErrorCode::NotFound),
        (ApiError::RouteNotFound, 404, ErrorCode::NotFound),
        (ApiError::MethodNotAllowed, 405, ErrorCode::BadRequest),
        (ApiError::Unavailable, 503, ErrorCode::Unavailable),
        (ApiError::TimedOut, 503, ErrorCode::Unavailable),
        (ApiError::Internal, 500, ErrorCode::InternalError),
    ];

    for (error, status, code) in table {
        assert_eq!(
            error.status_and_code(),
            (StatusCode::from_u16(status).unwrap(), code)
        );
    }
}

#[tokio::test]
async fn every_response_is_problem_json_with_the_five_core_members() {
    for error in [
        ApiError::invalid(issue("A")),
        ApiError::AreaNotFound(3),
        ApiError::RouteNotFound,
        ApiError::MethodNotAllowed,
        ApiError::Unavailable,
        ApiError::TimedOut,
        ApiError::Internal,
    ] {
        let (status, content_type, body) = render(error).await;

        assert_eq!(content_type, "application/problem+json");
        assert_eq!(body["type"], "about:blank");
        assert_eq!(body["status"], status.as_u16());
        assert_eq!(body["title"], status.canonical_reason().unwrap());
        assert_ne!(body["detail"].as_str().unwrap(), "");
        assert!(body["code"].is_string());
    }
}

#[tokio::test]
async fn one_issue_becomes_the_detail_and_the_errors_list() {
    let (status, _, body) = render(ApiError::invalid(issue("UNKNOWN_PROFILE"))).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["detail"], "alasan UNKNOWN_PROFILE");
    assert_eq!(
        body["errors"],
        json!([{
            "location": "query.profile",
            "code": "UNKNOWN_PROFILE",
            "detail": "alasan UNKNOWN_PROFILE"
        }])
    );
}

#[tokio::test]
async fn several_issues_get_a_general_detail_and_keep_their_order() {
    let (_, _, body) = render(ApiError::Invalid(vec![issue("A"), issue("B"), issue("C")])).await;

    assert_eq!(
        body["detail"],
        "Beberapa isian belum benar. Periksa daftar di bawah lalu coba lagi."
    );
    let codes: Vec<&str> = body["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["A", "B", "C"]);
}

#[tokio::test]
async fn no_issues_still_gives_a_422_with_the_general_detail_and_no_errors_member() {
    let (status, _, body) = render(ApiError::Invalid(vec![])).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.get("errors").is_none());
    assert!(
        body["detail"]
            .as_str()
            .unwrap()
            .starts_with("Beberapa isian")
    );
}

#[tokio::test]
async fn a_missing_area_names_its_number_for_every_extreme() {
    for id in [0, 1, i16::MAX, i16::MIN, -1] {
        let (status, _, body) = render(ApiError::AreaNotFound(id)).await;

        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(
            body["detail"],
            format!("Area dengan nomor {id} tidak ditemukan. Pilih area dari daftar.")
        );
        assert!(body.get("errors").is_none());
    }
}

#[tokio::test]
async fn server_side_errors_carry_only_friendly_text() {
    let (_, _, unavailable) = render(ApiError::Unavailable).await;
    let (_, _, internal) = render(ApiError::Internal).await;

    assert_eq!(
        unavailable["detail"],
        "Data sedang tidak bisa dijangkau. Coba lagi sebentar lagi."
    );
    assert_eq!(
        internal["detail"],
        "Terjadi masalah di sisi kami. Coba lagi nanti."
    );
    for body in [&unavailable, &internal] {
        assert!(body.get("errors").is_none());
        assert_eq!(body.as_object().unwrap().len(), 5);
    }
}

#[tokio::test]
async fn outside_the_router_there_is_no_request_id_to_report() {
    let (_, _, body) = render(ApiError::Internal).await;

    assert!(body.get("requestId").is_none());
}

#[test]
fn an_error_can_be_compared_and_cloned_for_tests() {
    let error = ApiError::AreaNotFound(1);

    assert_eq!(error.clone(), ApiError::AreaNotFound(1));
    assert_ne!(error, ApiError::AreaNotFound(2));
}

#[tokio::test]
async fn a_missing_record_is_a_404_that_says_what_the_caller_was_told() {
    let (status, _, body) = render(ApiError::Missing("Data tidak ditemukan.")).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "NOT_FOUND");
    assert_eq!(body["detail"], "Data tidak ditemukan.");
    assert!(body["errors"].is_null());
}
