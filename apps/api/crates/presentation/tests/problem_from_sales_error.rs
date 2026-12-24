use axum::http::StatusCode;
use pandu_application::paging::PageError;
use pandu_application::sales::{ImportError, RangeIssue, SalesError};
use pandu_domain::StorageError;
use pandu_domain::ports::SheetError;
use pandu_domain::sales::SaleFieldError;
use pandu_presentation::problem::ApiError;

fn outcome(error: SalesError) -> (StatusCode, String, String) {
    let api = ApiError::from(error);
    let status = api.status_and_code().0;
    let (place, code) = match api {
        ApiError::Invalid(issues) => (issues[0].location.clone(), issues[0].code.clone()),
        ApiError::Conflict(issue) => (issue.location, issue.code),
        _ => (String::new(), String::new()),
    };
    (status, place, code)
}

fn refused(error: ImportError) -> (StatusCode, String, String) {
    outcome(SalesError::Import(error))
}

#[test]
fn every_file_problem_names_the_field_and_a_stable_code() {
    for (error, place, code) in [
        (
            ImportError::Sheet(SheetError::NotBase64),
            "body.contentBase64",
            "FILE_UNREADABLE",
        ),
        (
            ImportError::Sheet(SheetError::TooLarge),
            "body.contentBase64",
            "FILE_TOO_LARGE",
        ),
        (
            ImportError::Sheet(SheetError::Unsupported),
            "body.fileName",
            "FILE_TYPE_UNSUPPORTED",
        ),
        (
            ImportError::Sheet(SheetError::Unreadable),
            "body.contentBase64",
            "FILE_UNREADABLE",
        ),
        (
            ImportError::Sheet(SheetError::TooManyRows),
            "body.contentBase64",
            "FILE_TOO_MANY_ROWS",
        ),
        (ImportError::Empty, "body.contentBase64", "FILE_EMPTY"),
        (
            ImportError::MissingColumns(vec!["jumlah"]),
            "body.contentBase64",
            "COLUMNS_MISSING",
        ),
        (
            ImportError::UnknownToken,
            "body.token",
            "IMPORT_TOKEN_INVALID",
        ),
    ] {
        assert_eq!(
            refused(error),
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                place.to_owned(),
                code.to_owned()
            )
        );
    }
    assert_eq!(
        refused(ImportError::Sheet(SheetError::Busy)).0,
        StatusCode::SERVICE_UNAVAILABLE
    );
}

#[test]
fn record_range_and_page_errors_keep_their_status() {
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    for (error, status, place) in [
        (
            SalesError::InvalidInput(vec![SaleFieldError::MenuItemRequired]),
            unprocessable,
            "body.menuItemId",
        ),
        (
            SalesError::InvalidRange(RangeIssue::Order),
            unprocessable,
            "query.from",
        ),
        (
            SalesError::InvalidPage(PageError::Page),
            unprocessable,
            "query.page",
        ),
        (
            SalesError::UnknownMenuItem,
            unprocessable,
            "body.menuItemId",
        ),
        (SalesError::MenuChanged, StatusCode::CONFLICT, "body.token"),
        (SalesError::NotFound, StatusCode::NOT_FOUND, ""),
        (
            SalesError::Infrastructure(StorageError::Unavailable),
            StatusCode::SERVICE_UNAVAILABLE,
            "",
        ),
    ] {
        let found = outcome(error);

        assert_eq!((found.0, found.1.as_str()), (status, place));
    }
}
