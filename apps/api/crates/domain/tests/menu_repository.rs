use pandu_domain::StorageError;
use pandu_domain::menu::MenuWriteError;

#[test]
fn a_storage_failure_keeps_its_meaning_when_writing() {
    assert_eq!(
        MenuWriteError::from(StorageError::Unavailable),
        MenuWriteError::Storage(StorageError::Unavailable)
    );
}
