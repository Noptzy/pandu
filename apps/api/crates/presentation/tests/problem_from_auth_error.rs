use std::time::Duration;

use pandu_application::auth::{AuthError, Conflict, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::business::BusinessNameError;
use pandu_domain::user::{EmailError, PasswordError, PersonNameError};
use pandu_presentation::problem::ApiError;

fn issues(error: AuthError) -> Vec<(String, String)> {
    let ApiError::Invalid(found) = ApiError::from(error) else {
        panic!("expected a validation error");
    };
    found
        .into_iter()
        .map(|issue| (issue.location, issue.code))
        .collect()
}

#[test]
fn every_field_error_has_its_own_location_and_code() {
    let table = [
        (
            InvalidInput::Name(PersonNameError::Empty),
            "body.name",
            "NAME_REQUIRED",
        ),
        (
            InvalidInput::Name(PersonNameError::TooFewLetters),
            "body.name",
            "NAME_TOO_SHORT",
        ),
        (
            InvalidInput::Name(PersonNameError::TooLong),
            "body.name",
            "NAME_TOO_LONG",
        ),
        (
            InvalidInput::Name(PersonNameError::ControlCharacter),
            "body.name",
            "NAME_INVALID",
        ),
        (
            InvalidInput::Email(EmailError::Empty),
            "body.email",
            "EMAIL_REQUIRED",
        ),
        (
            InvalidInput::Email(EmailError::TooLong),
            "body.email",
            "EMAIL_TOO_LONG",
        ),
        (
            InvalidInput::Email(EmailError::Invalid),
            "body.email",
            "EMAIL_INVALID",
        ),
        (
            InvalidInput::Password(PasswordError::Blank),
            "body.password",
            "PASSWORD_REQUIRED",
        ),
        (
            InvalidInput::Password(PasswordError::TooShort),
            "body.password",
            "PASSWORD_TOO_SHORT",
        ),
        (
            InvalidInput::Password(PasswordError::TooLong),
            "body.password",
            "PASSWORD_TOO_LONG",
        ),
        (
            InvalidInput::BusinessName(BusinessNameError::Empty),
            "body.businessName",
            "BUSINESS_NAME_REQUIRED",
        ),
        (
            InvalidInput::BusinessName(BusinessNameError::TooFewLetters),
            "body.businessName",
            "BUSINESS_NAME_TOO_SHORT",
        ),
        (
            InvalidInput::BusinessName(BusinessNameError::TooLong),
            "body.businessName",
            "BUSINESS_NAME_TOO_LONG",
        ),
        (
            InvalidInput::BusinessName(BusinessNameError::ControlCharacter),
            "body.businessName",
            "BUSINESS_NAME_INVALID",
        ),
    ];

    for (input, location, code) in table {
        assert_eq!(
            issues(AuthError::InvalidInput(vec![input.clone()])),
            [(location.to_owned(), code.to_owned())],
            "{input:?}"
        );
    }
}

#[test]
fn several_issues_keep_their_order() {
    let found = issues(AuthError::InvalidInput(vec![
        InvalidInput::Email(EmailError::Empty),
        InvalidInput::Password(PasswordError::Blank),
    ]));

    assert_eq!(found[0].1, "EMAIL_REQUIRED");
    assert_eq!(found[1].1, "PASSWORD_REQUIRED");
}

#[test]
fn the_other_errors_map_to_their_api_errors() {
    assert_eq!(
        ApiError::from(AuthError::InvalidCredentials),
        ApiError::InvalidCredentials
    );
    assert_eq!(
        ApiError::from(AuthError::Unauthenticated),
        ApiError::Unauthenticated
    );
    assert_eq!(ApiError::from(AuthError::Forbidden), ApiError::Forbidden);
    assert_eq!(
        ApiError::from(AuthError::RateLimited {
            retry_after: Duration::from_secs(9)
        }),
        ApiError::RateLimited(Duration::from_secs(9))
    );
    let ApiError::Conflict(issue) = ApiError::from(AuthError::Conflict(Conflict::EmailTaken))
    else {
        panic!("expected a conflict");
    };
    assert_eq!(
        (issue.location.as_str(), issue.code.as_str()),
        ("body.email", "EMAIL_TAKEN")
    );
}

#[test]
fn storage_failures_become_generic_errors_and_never_carry_their_text() {
    assert_eq!(
        ApiError::from(AuthError::Infrastructure(StorageError::Unavailable)),
        ApiError::Unavailable
    );
    let internal = ApiError::from(AuthError::Infrastructure(StorageError::Corrupt(
        "rahasia-driver".to_owned(),
    )));

    assert_eq!(internal, ApiError::Internal);
    assert!(!format!("{internal:?}").contains("rahasia"));
}

#[test]
fn an_invalid_reset_link_is_one_422_issue_on_the_token_field() {
    assert_eq!(
        issues(AuthError::InvalidResetToken),
        [("body.token".to_owned(), "RESET_TOKEN_INVALID".to_owned())]
    );
}

#[test]
fn the_invalid_reset_link_detail_tells_the_person_what_to_do() {
    let ApiError::Invalid(found) = ApiError::from(AuthError::InvalidResetToken) else {
        panic!("expected a validation error");
    };

    assert!(found[0].detail.contains("tidak berlaku"));
    assert!(found[0].detail.contains("Minta tautan baru"));
}
