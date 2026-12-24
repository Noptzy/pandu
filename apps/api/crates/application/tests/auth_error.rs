use std::time::Duration;

use pandu_application::auth::{AuthError, Conflict, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::user::{EmailError, PasswordError};

#[test]
fn messages_are_plain_and_name_no_account() {
    assert_eq!(
        AuthError::InvalidCredentials.to_string(),
        "email atau kata sandi salah"
    );
    assert_eq!(
        AuthError::Conflict(Conflict::EmailTaken).to_string(),
        "email sudah terdaftar"
    );
    assert_eq!(
        AuthError::InvalidInput(vec![
            InvalidInput::Email(EmailError::Empty),
            InvalidInput::Password(PasswordError::TooShort)
        ])
        .to_string(),
        "2 isian tidak valid"
    );
}

#[test]
fn rate_limits_carry_their_wait() {
    let error = AuthError::RateLimited {
        retry_after: Duration::from_mins(1),
    };

    assert!(error.to_string().contains("60"));
    assert_eq!(
        error,
        AuthError::RateLimited {
            retry_after: Duration::from_mins(1)
        }
    );
}

#[test]
fn storage_errors_convert_with_question_mark() {
    let error: AuthError = StorageError::Unavailable.into();

    assert_eq!(error, AuthError::Infrastructure(StorageError::Unavailable));
}

#[test]
fn field_errors_convert_into_invalid_input_entries() {
    let issue: InvalidInput = PasswordError::TooLong.into();

    assert_eq!(issue, InvalidInput::Password(PasswordError::TooLong));
}

#[test]
fn an_invalid_reset_link_has_a_plain_message_naming_no_account() {
    assert_eq!(
        AuthError::InvalidResetToken.to_string(),
        "tautan atur ulang kata sandi tidak berlaku"
    );
}

#[test]
fn invalid_input_wraps_one_field_error_into_a_list_of_one() {
    assert_eq!(
        AuthError::invalid_input(EmailError::Invalid),
        AuthError::InvalidInput(vec![InvalidInput::Email(EmailError::Invalid)])
    );
}
