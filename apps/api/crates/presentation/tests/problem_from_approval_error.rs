use pandu_application::approval::{ActionFailure, ApprovalError};
use pandu_domain::StorageError;
use pandu_domain::approval::{ActionError, ActionKind, ApprovalStatus};
use pandu_presentation::problem::{APPROVAL_NOT_FOUND, ApiError};

fn issue(error: ApprovalError) -> (bool, String, String) {
    let (conflict, found) = match ApiError::from(error) {
        ApiError::Conflict(found) => (true, found),
        ApiError::Invalid(mut found) => (false, found.remove(0)),
        other => panic!("expected a field issue, got {other:?}"),
    };
    (conflict, found.location, found.code)
}

fn expected(conflict: bool, location: &str, code: &str) -> (bool, String, String) {
    (conflict, location.to_owned(), code.to_owned())
}

#[test]
fn a_decided_request_and_an_action_that_is_not_ready_are_conflicts() {
    assert_eq!(
        issue(ApprovalError::AlreadyDecided(ApprovalStatus::Rejected)),
        expected(true, "path.id", "ALREADY_DECIDED")
    );
    assert_eq!(
        issue(ApprovalError::Action(ActionFailure::Unavailable(
            ActionKind::DeleteDuplicateSales
        ))),
        expected(true, "path.id", "ACTION_UNAVAILABLE")
    );
}

#[test]
fn bad_input_names_where_it_came_from() {
    let table = [
        (
            ApprovalError::UnknownStatusFilter("rahasia".to_owned()),
            "query.status",
            "UNKNOWN_STATUS",
        ),
        (
            ApprovalError::InvalidAction(ActionError::EmptyPlan),
            "body",
            "EMPTY_PLAN",
        ),
        (
            ApprovalError::InvalidAction(ActionError::ZeroQuantity),
            "body",
            "ZERO_QUANTITY",
        ),
        (
            ApprovalError::InvalidAction(ActionError::NoSalesSelected),
            "body",
            "NO_SALES_SELECTED",
        ),
        (
            ApprovalError::Action(ActionFailure::UnknownArea(99)),
            "body.areaId",
            "AREA_UNKNOWN",
        ),
    ];

    for (error, location, code) in table {
        assert_eq!(issue(error), expected(false, location, code));
    }
}

#[test]
fn the_rejected_filter_value_is_never_echoed_back() {
    let error = ApprovalError::UnknownStatusFilter("rahasia".to_owned());

    let ApiError::Invalid(found) = ApiError::from(error) else {
        panic!("expected a validation error");
    };

    assert!(!found[0].detail.contains("rahasia"));
}

#[test]
fn a_missing_request_is_404_and_storage_problems_keep_their_status() {
    assert_eq!(
        ApiError::from(ApprovalError::NotFound),
        ApiError::Missing(APPROVAL_NOT_FOUND)
    );
    for failure in [
        ApprovalError::Infrastructure(StorageError::Unavailable),
        ApprovalError::Action(ActionFailure::Storage(StorageError::Unavailable)),
    ] {
        assert_eq!(ApiError::from(failure), ApiError::Unavailable);
    }
    assert_eq!(
        ApiError::from(ApprovalError::Infrastructure(StorageError::Corrupt(
            "x".to_owned()
        ))),
        ApiError::Internal
    );
}
