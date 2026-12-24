use pandu_application::area::{AreaError, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::area::{CompareError, UnknownProfile};

#[test]
fn an_unknown_profile_becomes_invalid_input() {
    let error = AreaError::from(UnknownProfile("bakery".to_owned()));
    assert_eq!(
        error,
        AreaError::InvalidInput(InvalidInput::UnknownProfile("bakery".to_owned()))
    );
}

#[test]
fn a_wrong_area_count_becomes_invalid_input() {
    assert_eq!(
        AreaError::from(CompareError::AreaCount(4)),
        AreaError::InvalidInput(InvalidInput::AreaCount(4))
    );
}

#[test]
fn a_blank_or_repeated_name_is_a_data_fault_not_a_user_mistake() {
    for error in [
        CompareError::BlankName,
        CompareError::Duplicate("Coblong".to_owned()),
    ] {
        assert!(matches!(
            AreaError::from(error),
            AreaError::Infrastructure(StorageError::Corrupt(_))
        ));
    }
}

#[test]
fn a_storage_failure_becomes_an_infrastructure_error() {
    assert_eq!(
        AreaError::from(StorageError::Unavailable),
        AreaError::Infrastructure(StorageError::Unavailable)
    );
}

#[test]
fn the_three_kinds_of_failure_stay_distinct() {
    let invalid = AreaError::from(InvalidInput::AreaCount(1));
    let missing = AreaError::NotFound(1);
    let broken = AreaError::from(StorageError::Unavailable);
    assert!(matches!(invalid, AreaError::InvalidInput(_)));
    assert!(matches!(missing, AreaError::NotFound(_)));
    assert!(matches!(broken, AreaError::Infrastructure(_)));
    assert_ne!(invalid, missing);
    assert_ne!(missing, broken);
}

#[test]
fn messages_are_plain_indonesian() {
    assert_eq!(
        InvalidInput::UnknownProfile("x".to_owned()).to_string(),
        "profil \"x\" tidak dikenal"
    );
    assert_eq!(
        InvalidInput::AreaCount(4).to_string(),
        "perbandingan butuh 2 sampai 3 area, bukan 4"
    );
    assert_eq!(
        InvalidInput::DuplicateArea(7).to_string(),
        "area 7 dipilih lebih dari sekali"
    );
    assert_eq!(AreaError::NotFound(9).to_string(), "area 9 tidak ditemukan");
    assert_eq!(
        AreaError::from(StorageError::Unavailable).to_string(),
        "penyimpanan tidak bisa dijangkau"
    );
}
