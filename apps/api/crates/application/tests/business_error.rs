use pandu_application::business::{BusinessError, InvalidAnswer};
use pandu_domain::StorageError;
use pandu_domain::business::BusinessNameError;

#[test]
fn messages_are_short_and_plain() {
    assert_eq!(BusinessError::NotFound.to_string(), "usaha tidak ditemukan");
    assert_eq!(BusinessError::Forbidden.to_string(), "tidak punya akses");
    assert_eq!(
        BusinessError::InvalidInput(vec![InvalidAnswer::AreaRequired]).to_string(),
        "1 isian tidak valid"
    );
}

#[test]
fn name_errors_convert_into_answers_and_storage_errors_into_failures() {
    let answer: InvalidAnswer = BusinessNameError::Empty.into();
    let failure: BusinessError = StorageError::Unavailable.into();

    assert_eq!(answer, InvalidAnswer::Name(BusinessNameError::Empty));
    assert_eq!(
        failure,
        BusinessError::Infrastructure(StorageError::Unavailable)
    );
}

#[test]
fn a_name_that_does_not_match_has_its_own_plain_message() {
    assert_eq!(
        BusinessError::ConfirmMismatch.to_string(),
        "nama usaha yang diketik tidak sama"
    );
}
