use pandu_application::business::{BusinessError, InvalidAnswer};
use pandu_domain::StorageError;
use pandu_domain::business::{BusinessNameError, UnknownWelcomeOption};
use pandu_presentation::problem::ApiError;

fn option() -> UnknownWelcomeOption {
    UnknownWelcomeOption {
        kind: "x",
        value: "rahasia-nilai".to_owned(),
    }
}

fn issue(answer: InvalidAnswer) -> (String, String) {
    let ApiError::Invalid(found) = ApiError::from(BusinessError::InvalidInput(vec![answer])) else {
        panic!("expected a validation error");
    };
    (found[0].location.clone(), found[0].code.clone())
}

#[test]
fn every_answer_error_names_its_field_and_code() {
    let table = [
        (
            InvalidAnswer::Name(BusinessNameError::Empty),
            "body.name",
            "NAME_REQUIRED",
        ),
        (
            InvalidAnswer::Name(BusinessNameError::TooFewLetters),
            "body.name",
            "NAME_TOO_SHORT",
        ),
        (
            InvalidAnswer::Name(BusinessNameError::TooLong),
            "body.name",
            "NAME_TOO_LONG",
        ),
        (
            InvalidAnswer::Name(BusinessNameError::ControlCharacter),
            "body.name",
            "NAME_INVALID",
        ),
        (
            InvalidAnswer::Stage(option()),
            "body.stage",
            "STAGE_UNKNOWN",
        ),
        (
            InvalidAnswer::FnbType(option()),
            "body.fnbType",
            "FNB_TYPE_UNKNOWN",
        ),
        (
            InvalidAnswer::Customer(option()),
            "body.customers",
            "CUSTOMER_UNKNOWN",
        ),
        (
            InvalidAnswer::PriceRange(option()),
            "body.priceRange",
            "PRICE_RANGE_UNKNOWN",
        ),
        (
            InvalidAnswer::TooManyCustomers,
            "body.customers",
            "CUSTOMERS_TOO_MANY",
        ),
        (InvalidAnswer::AreaOutOfRange, "body.areaId", "AREA_UNKNOWN"),
        (InvalidAnswer::UnknownArea, "body.areaId", "AREA_UNKNOWN"),
        (InvalidAnswer::AreaRequired, "body.areaId", "AREA_REQUIRED"),
        (
            InvalidAnswer::AreaNotAllowed,
            "body.areaId",
            "AREA_NOT_ALLOWED",
        ),
    ];

    for (answer, location, code) in table {
        assert_eq!(
            issue(answer.clone()),
            (location.to_owned(), code.to_owned()),
            "{answer:?}"
        );
    }
}

#[test]
fn the_rejected_value_is_never_echoed_back() {
    let ApiError::Invalid(found) =
        ApiError::from(BusinessError::InvalidInput(vec![InvalidAnswer::Stage(
            option(),
        )]))
    else {
        panic!("expected a validation error");
    };

    assert!(!found[0].detail.contains("rahasia"));
}

#[test]
fn the_other_errors_map_to_their_api_errors() {
    assert_eq!(
        ApiError::from(BusinessError::NotFound),
        ApiError::BusinessNotFound
    );
    assert_eq!(
        ApiError::from(BusinessError::Forbidden),
        ApiError::Forbidden
    );
    assert_eq!(
        ApiError::from(BusinessError::Infrastructure(StorageError::Unavailable)),
        ApiError::Unavailable
    );
    assert_eq!(
        ApiError::from(BusinessError::Infrastructure(StorageError::Corrupt(
            "x".to_owned()
        ))),
        ApiError::Internal
    );
}

#[test]
fn a_name_that_does_not_match_is_one_422_issue_on_confirm_name() {
    let ApiError::Invalid(found) = ApiError::from(BusinessError::ConfirmMismatch) else {
        panic!("expected a validation error");
    };

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].location, "body.confirmName");
    assert_eq!(found[0].code, "CONFIRM_MISMATCH");
    assert!(found[0].detail.contains("Ketik persis"));
}
