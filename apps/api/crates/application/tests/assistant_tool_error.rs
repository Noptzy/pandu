use pandu_application::area::{AreaError, InvalidInput};
use pandu_application::assistant::ToolError;
use pandu_domain::StorageError;

#[test]
fn storage_details_never_reach_the_message() {
    let error = ToolError::from(StorageError::Corrupt("tabel area rusak".to_owned()));

    assert_eq!(error, ToolError::Unavailable);
    assert!(!error.to_string().contains("tabel"));
}

#[test]
fn area_failures_become_plain_sentences() {
    let missing = ToolError::from(AreaError::NotFound(99));
    let invalid = ToolError::from(AreaError::InvalidInput(InvalidInput::UnknownProfile(
        "teh".to_owned(),
    )));
    let storage = ToolError::from(AreaError::Infrastructure(StorageError::Unavailable));

    assert!(missing.to_string().contains("tidak ada"));
    assert!(matches!(invalid, ToolError::InvalidArguments(_)));
    assert_eq!(storage, ToolError::Unavailable);
    assert_eq!(ToolError::invalid("x").to_string(), "x");
    assert!(ToolError::NotAllowed.to_string().contains("akun"));
}
