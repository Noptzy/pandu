use pandu_domain::ports::{MAX_DATA_ROWS, MAX_FILE_BYTES, SheetError};

#[test]
fn the_limits_are_two_megabytes_and_five_thousand_rows() {
    assert_eq!(MAX_FILE_BYTES, 2 * 1024 * 1024);
    assert_eq!(MAX_DATA_ROWS, 5_000);
    assert_eq!(SheetError::TooLarge.to_string(), "file terlalu besar");
}
