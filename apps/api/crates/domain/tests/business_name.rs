use pandu_domain::business::{
    BUSINESS_NAME_MAX_LENGTH, BUSINESS_NAME_MIN_LETTERS, BusinessName, BusinessNameError,
};

#[test]
fn accepts_a_normal_name() {
    let name = BusinessName::parse("Kopi Senja").expect("valid");
    assert_eq!(name.as_str(), "Kopi Senja");
    assert_eq!(name.to_string(), "Kopi Senja");
}

#[test]
fn trims_surrounding_whitespace_and_keeps_case() {
    let name = BusinessName::parse("  \tWarung  Bu Ratna \n").expect("valid");
    assert_eq!(name.as_str(), "Warung  Bu Ratna");
}

#[test]
fn accepts_exactly_two_letters() {
    assert!(BusinessName::parse("Ab").is_ok());
    assert!(BusinessName::parse("  Ab  ").is_ok());
}

#[test]
fn rejects_one_letter() {
    assert_eq!(
        BusinessName::parse("A").unwrap_err(),
        BusinessNameError::TooFewLetters
    );
    assert_eq!(
        BusinessName::parse(" A ").unwrap_err(),
        BusinessNameError::TooFewLetters
    );
}

#[test]
fn rejects_one_letter_padded_with_digits_and_symbols() {
    for raw in ["A1", "1A", "7-A", "A!!!", "... A ...", "A&"] {
        assert_eq!(
            BusinessName::parse(raw).unwrap_err(),
            BusinessNameError::TooFewLetters,
            "{raw}"
        );
    }
}

#[test]
fn rejects_digits_only_and_symbols_only() {
    for raw in ["12", "2026", "99999999", "!!", "&&&", "-- --", "😀😀"] {
        assert_eq!(
            BusinessName::parse(raw).unwrap_err(),
            BusinessNameError::TooFewLetters,
            "{raw}"
        );
    }
}

#[test]
fn accepts_digits_mixed_with_enough_letters() {
    assert!(BusinessName::parse("7 Eleven").is_ok());
    assert!(BusinessName::parse("Ab12").is_ok());
    assert!(BusinessName::parse("A1b").is_ok());
}

#[test]
fn rejects_empty_and_whitespace_only() {
    for raw in ["", " ", "\t\n  ", "\u{a0}\u{3000}"] {
        assert_eq!(
            BusinessName::parse(raw).unwrap_err(),
            BusinessNameError::Empty,
            "{raw:?}"
        );
    }
}

#[test]
fn counts_unicode_letters() {
    for raw in ["Éé", "Ñandú", "Çay", "ßß", "Кофе", "咖啡", "قهوة", "กข"] {
        assert!(BusinessName::parse(raw).is_ok(), "{raw}");
    }
}

#[test]
fn one_unicode_letter_is_still_too_few() {
    assert_eq!(
        BusinessName::parse("É").unwrap_err(),
        BusinessNameError::TooFewLetters
    );
    assert_eq!(
        BusinessName::parse("咖").unwrap_err(),
        BusinessNameError::TooFewLetters
    );
}

#[test]
fn rejects_control_characters_inside_the_name() {
    for raw in [
        "Kopi\nSenja",
        "Kopi\tSenja",
        "Kopi\u{0}Senja",
        "Kopi\rSenja",
        "Kopi\u{7f}Senja",
    ] {
        assert_eq!(
            BusinessName::parse(raw).unwrap_err(),
            BusinessNameError::ControlCharacter,
            "{raw:?}"
        );
    }
}

#[test]
fn accepts_exactly_the_maximum_length() {
    let raw = "a".repeat(BUSINESS_NAME_MAX_LENGTH);
    assert!(BusinessName::parse(&raw).is_ok());
}

#[test]
fn rejects_one_character_over_the_maximum() {
    let raw = "a".repeat(BUSINESS_NAME_MAX_LENGTH + 1);
    assert_eq!(
        BusinessName::parse(&raw).unwrap_err(),
        BusinessNameError::TooLong
    );
}

#[test]
fn counts_characters_not_bytes_for_the_maximum() {
    let at_limit = "é".repeat(BUSINESS_NAME_MAX_LENGTH);
    assert!(at_limit.len() > BUSINESS_NAME_MAX_LENGTH);
    assert!(BusinessName::parse(&at_limit).is_ok());
    let over_limit = "咖".repeat(BUSINESS_NAME_MAX_LENGTH + 1);
    assert_eq!(
        BusinessName::parse(&over_limit).unwrap_err(),
        BusinessNameError::TooLong
    );
}

#[test]
fn maximum_length_is_measured_after_trimming() {
    let raw = format!("  {}  ", "a".repeat(BUSINESS_NAME_MAX_LENGTH));
    assert!(BusinessName::parse(&raw).is_ok());
}

#[test]
fn rejects_a_huge_name() {
    let raw = "a".repeat(100_000);
    assert_eq!(
        BusinessName::parse(&raw).unwrap_err(),
        BusinessNameError::TooLong
    );
}

#[test]
fn the_letter_rule_matches_the_constant() {
    assert_eq!(BUSINESS_NAME_MIN_LETTERS, 2);
}

#[test]
fn names_with_the_same_text_are_equal_and_case_is_significant() {
    let first = BusinessName::parse("Kopi Senja").expect("valid");
    let second = BusinessName::parse(" Kopi Senja ").expect("valid");
    let other_case = BusinessName::parse("kopi senja").expect("valid");
    assert_eq!(first, second);
    assert_ne!(first, other_case);
}

#[test]
fn error_messages_are_indonesian_and_plain() {
    assert_eq!(
        BusinessNameError::Empty.to_string(),
        "nama usaha tidak boleh kosong"
    );
    assert_eq!(
        BusinessNameError::TooFewLetters.to_string(),
        "nama usaha minimal 2 huruf"
    );
    assert_eq!(
        BusinessNameError::TooLong.to_string(),
        "nama usaha maksimal 80 karakter"
    );
    assert_eq!(
        BusinessNameError::ControlCharacter.to_string(),
        "nama usaha tidak boleh berisi karakter kontrol"
    );
}
