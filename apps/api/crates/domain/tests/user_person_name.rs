use pandu_domain::user::{
    PERSON_NAME_MAX_LENGTH, PERSON_NAME_MIN_LETTERS, PersonName, PersonNameError,
};

#[test]
fn accepts_a_normal_name_and_keeps_its_case() {
    let name = PersonName::parse("Rani Lestari").expect("valid");
    assert_eq!(name.as_str(), "Rani Lestari");
    assert_eq!(name.to_string(), "Rani Lestari");
}

#[test]
fn trims_surrounding_whitespace() {
    let name = PersonName::parse("  \tRani Lestari \n").expect("valid");
    assert_eq!(name.as_str(), "Rani Lestari");
}

#[test]
fn accepts_exactly_two_letters() {
    assert!(PersonName::parse("Al").is_ok());
    assert!(PersonName::parse("  Al  ").is_ok());
    assert_eq!(PERSON_NAME_MIN_LETTERS, 2);
}

#[test]
fn rejects_one_letter_with_or_without_padding() {
    for raw in ["A", " A ", "A1", "1A", "A.", "... A ...", "7-A"] {
        assert_eq!(
            PersonName::parse(raw).unwrap_err(),
            PersonNameError::TooFewLetters,
            "{raw}"
        );
    }
}

#[test]
fn rejects_digits_only_and_symbols_only() {
    for raw in ["12", "2026", "!!", "-- --", "😀😀"] {
        assert_eq!(
            PersonName::parse(raw).unwrap_err(),
            PersonNameError::TooFewLetters,
            "{raw}"
        );
    }
}

#[test]
fn rejects_empty_and_whitespace_only() {
    for raw in ["", " ", "\t\n  ", "\u{a0}\u{3000}"] {
        assert_eq!(
            PersonName::parse(raw).unwrap_err(),
            PersonNameError::Empty,
            "{raw:?}"
        );
    }
}

#[test]
fn accepts_unicode_names() {
    for raw in [
        "Siti Nurhaliza",
        "José Ñandú",
        "Ольга",
        "李小龍",
        "محمد",
        "Şule",
    ] {
        assert!(PersonName::parse(raw).is_ok(), "{raw}");
    }
}

#[test]
fn one_unicode_letter_is_still_too_few() {
    assert_eq!(
        PersonName::parse("É").unwrap_err(),
        PersonNameError::TooFewLetters
    );
    assert_eq!(
        PersonName::parse("李").unwrap_err(),
        PersonNameError::TooFewLetters
    );
}

#[test]
fn rejects_control_characters_inside_the_name() {
    for raw in [
        "Rani\nLestari",
        "Rani\tLestari",
        "Rani\u{0}Lestari",
        "Rani\u{7f}",
    ] {
        assert_eq!(
            PersonName::parse(raw).unwrap_err(),
            PersonNameError::ControlCharacter,
            "{raw:?}"
        );
    }
}

#[test]
fn accepts_exactly_the_maximum_length_and_rejects_one_more() {
    assert!(PersonName::parse(&"a".repeat(PERSON_NAME_MAX_LENGTH)).is_ok());
    assert_eq!(
        PersonName::parse(&"a".repeat(PERSON_NAME_MAX_LENGTH + 1)).unwrap_err(),
        PersonNameError::TooLong
    );
}

#[test]
fn counts_characters_not_bytes_for_the_maximum() {
    let at_limit = "é".repeat(PERSON_NAME_MAX_LENGTH);
    assert!(at_limit.len() > PERSON_NAME_MAX_LENGTH);
    assert!(PersonName::parse(&at_limit).is_ok());
    let over_limit = "李".repeat(PERSON_NAME_MAX_LENGTH + 1);
    assert_eq!(
        PersonName::parse(&over_limit).unwrap_err(),
        PersonNameError::TooLong
    );
}

#[test]
fn maximum_length_is_measured_after_trimming() {
    let raw = format!("  {}  ", "a".repeat(PERSON_NAME_MAX_LENGTH));
    assert!(PersonName::parse(&raw).is_ok());
}

#[test]
fn rejects_a_huge_name() {
    assert_eq!(
        PersonName::parse(&"a".repeat(100_000)).unwrap_err(),
        PersonNameError::TooLong
    );
}

#[test]
fn first_name_is_the_first_whitespace_separated_word() {
    for (raw, expected) in [
        ("Rani Lestari", "Rani"),
        ("Rani", "Rani"),
        ("  Rani   Dewi  Lestari ", "Rani"),
        ("Rani\u{a0}Lestari", "Rani"),
        ("Rani\u{3000}Lestari", "Rani"),
        ("A. Rani", "A."),
        ("李 小龍", "李"),
    ] {
        let name = PersonName::parse(raw).expect("valid");
        assert_eq!(name.first_name(), expected, "{raw}");
    }
}

#[test]
fn names_with_the_same_text_are_equal_and_case_is_significant() {
    let first = PersonName::parse("Rani").expect("valid");
    let second = PersonName::parse(" Rani ").expect("valid");
    let other_case = PersonName::parse("rani").expect("valid");
    assert_eq!(first, second);
    assert_ne!(first, other_case);
}

#[test]
fn error_messages_are_indonesian_and_plain() {
    assert_eq!(
        PersonNameError::Empty.to_string(),
        "nama tidak boleh kosong"
    );
    assert_eq!(
        PersonNameError::TooFewLetters.to_string(),
        "nama minimal 2 huruf"
    );
    assert_eq!(
        PersonNameError::TooLong.to_string(),
        "nama maksimal 80 karakter"
    );
    assert_eq!(
        PersonNameError::ControlCharacter.to_string(),
        "nama tidak boleh berisi karakter kontrol"
    );
}
