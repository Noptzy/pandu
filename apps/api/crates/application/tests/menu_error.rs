use pandu_application::menu::MenuError;
use pandu_domain::StorageError;
use pandu_domain::menu::MenuWriteError;

#[test]
fn write_failures_keep_their_meaning() {
    assert_eq!(
        MenuError::from(MenuWriteError::NameTaken),
        MenuError::NameTaken
    );
    assert_eq!(
        MenuError::from(MenuWriteError::Missing),
        MenuError::NotFound
    );
    assert_eq!(
        MenuError::from(MenuWriteError::Storage(StorageError::Unavailable)),
        MenuError::Infrastructure(StorageError::Unavailable)
    );
}
