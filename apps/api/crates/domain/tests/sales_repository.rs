use pandu_domain::StorageError;
use pandu_domain::sales::SaleWriteError;

#[test]
fn a_storage_failure_keeps_its_meaning_when_writing() {
    assert_eq!(
        SaleWriteError::from(StorageError::Unavailable),
        SaleWriteError::Storage(StorageError::Unavailable)
    );
    assert_eq!(
        SaleWriteError::UnknownMenuItem.to_string(),
        "menu tidak ada di daftar"
    );
}
