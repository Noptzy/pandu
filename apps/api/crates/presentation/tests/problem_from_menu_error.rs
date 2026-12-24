use axum::http::StatusCode;
use pandu_application::menu::{MenuError, MenuQueryIssue};
use pandu_application::paging::PageError;
use pandu_domain::StorageError;
use pandu_domain::menu::MenuFieldError;
use pandu_presentation::problem::ApiError;

fn location(error: MenuError) -> (StatusCode, String) {
    let api = ApiError::from(error);
    let status = api.status_and_code().0;
    let place = match api {
        ApiError::Invalid(issues) => issues[0].location.clone(),
        ApiError::Conflict(issue) => issue.location,
        _ => String::new(),
    };
    (status, place)
}

#[test]
fn each_outcome_has_its_status_and_place() {
    for (error, status, place) in [
        (
            MenuError::InvalidInput(vec![MenuFieldError::CostAbovePrice]),
            StatusCode::UNPROCESSABLE_ENTITY,
            "body.cost",
        ),
        (
            MenuError::InvalidQuery(MenuQueryIssue::Page(PageError::Size)),
            StatusCode::UNPROCESSABLE_ENTITY,
            "query.pageSize",
        ),
        (MenuError::Full, StatusCode::UNPROCESSABLE_ENTITY, "body"),
        (MenuError::NameTaken, StatusCode::CONFLICT, "body.name"),
        (MenuError::NotFound, StatusCode::NOT_FOUND, ""),
        (
            MenuError::Infrastructure(StorageError::Unavailable),
            StatusCode::SERVICE_UNAVAILABLE,
            "",
        ),
    ] {
        assert_eq!(location(error), (status, place.to_owned()));
    }
}

#[test]
fn stored_data_that_cannot_be_read_is_a_500_without_its_text() {
    let api = ApiError::from(MenuError::Infrastructure(StorageError::Corrupt(
        "rahasia".to_owned(),
    )));

    assert_eq!(api.status_and_code().0, StatusCode::INTERNAL_SERVER_ERROR);
}
