use pandu_domain::StorageError;

#[test]
fn unavailable_and_corrupt_are_different_failures() {
    assert_ne!(
        StorageError::Unavailable,
        StorageError::Corrupt("rusak".to_owned())
    );
}

#[test]
fn messages_are_plain_indonesian() {
    assert_eq!(
        StorageError::Unavailable.to_string(),
        "penyimpanan tidak bisa dijangkau"
    );
    assert_eq!(
        StorageError::Corrupt("faktor di luar rentang".to_owned()).to_string(),
        "data tersimpan tidak valid: faktor di luar rentang"
    );
}

#[test]
fn an_empty_reason_is_still_a_corrupt_error() {
    assert_eq!(
        StorageError::Corrupt(String::new()).to_string(),
        "data tersimpan tidak valid: "
    );
}
