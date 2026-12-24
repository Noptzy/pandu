use pandu_domain::user::{PASSWORD_MAX_LENGTH, PASSWORD_MIN_LENGTH, Password, PasswordError};

#[test]
fn accepts_a_normal_password() {
    let password = Password::parse("kopi-senja-2026").expect("valid");
    assert_eq!(password.expose(), "kopi-senja-2026");
}

#[test]
fn accepts_exactly_the_minimum_length() {
    assert!(Password::parse(&"a".repeat(PASSWORD_MIN_LENGTH)).is_ok());
}

#[test]
fn rejects_one_character_below_the_minimum() {
    assert_eq!(
        Password::parse(&"a".repeat(PASSWORD_MIN_LENGTH - 1)).unwrap_err(),
        PasswordError::TooShort
    );
}

#[test]
fn accepts_exactly_the_maximum_length() {
    assert!(Password::parse(&"a".repeat(PASSWORD_MAX_LENGTH)).is_ok());
}

#[test]
fn rejects_one_character_over_the_maximum() {
    assert_eq!(
        Password::parse(&"a".repeat(PASSWORD_MAX_LENGTH + 1)).unwrap_err(),
        PasswordError::TooLong
    );
}

#[test]
fn rejects_a_huge_password() {
    assert_eq!(
        Password::parse(&"a".repeat(1_000_000)).unwrap_err(),
        PasswordError::TooLong
    );
}

#[test]
fn rejects_empty_and_only_whitespace_of_any_length() {
    for raw in [
        String::new(),
        " ".to_owned(),
        " ".repeat(PASSWORD_MIN_LENGTH),
        " ".repeat(PASSWORD_MAX_LENGTH + 50),
        "\t\n\r \u{a0}\u{3000}\t\n\r \u{a0}".to_owned(),
    ] {
        assert_eq!(
            Password::parse(&raw).unwrap_err(),
            PasswordError::Blank,
            "{raw:?}"
        );
    }
}

#[test]
fn keeps_surrounding_spaces_as_part_of_the_password() {
    let password = Password::parse("  sandi rahasia  ").expect("valid");
    assert_eq!(password.expose(), "  sandi rahasia  ");
}

#[test]
fn counts_characters_not_bytes() {
    let minimum_multibyte = "é".repeat(PASSWORD_MIN_LENGTH);
    assert!(minimum_multibyte.len() > PASSWORD_MIN_LENGTH);
    assert!(Password::parse(&minimum_multibyte).is_ok());
    let below_multibyte = "é".repeat(PASSWORD_MIN_LENGTH - 1);
    assert_eq!(
        Password::parse(&below_multibyte).unwrap_err(),
        PasswordError::TooShort
    );
    let maximum_multibyte = "🙂".repeat(PASSWORD_MAX_LENGTH);
    assert!(Password::parse(&maximum_multibyte).is_ok());
    let over_multibyte = "🙂".repeat(PASSWORD_MAX_LENGTH + 1);
    assert_eq!(
        Password::parse(&over_multibyte).unwrap_err(),
        PasswordError::TooLong
    );
}

#[test]
fn accepts_only_digits_and_only_symbols_because_there_are_no_composition_rules() {
    assert!(Password::parse("123456789012").is_ok());
    assert!(Password::parse("!!!!!!!!!!!!").is_ok());
}

#[test]
fn short_password_with_inner_spaces_is_too_short_not_blank() {
    assert_eq!(Password::parse("a b").unwrap_err(), PasswordError::TooShort);
}

#[test]
fn debug_never_shows_the_raw_value() {
    let password = Password::parse("rahasia-banget-123").expect("valid");
    let shown = format!("{password:?}");
    assert_eq!(shown, "Password(***)");
    assert!(!shown.contains("rahasia"));
    assert!(!format!("{password:#?}").contains("rahasia"));
}

#[test]
fn debug_of_a_result_never_shows_the_raw_value() {
    let result = Password::parse("rahasia-banget-123");
    assert!(!format!("{result:?}").contains("rahasia"));
}

#[test]
fn error_messages_are_indonesian_and_plain() {
    assert_eq!(
        PasswordError::TooShort.to_string(),
        "kata sandi minimal 12 karakter"
    );
    assert_eq!(
        PasswordError::TooLong.to_string(),
        "kata sandi maksimal 128 karakter"
    );
    assert_eq!(
        PasswordError::Blank.to_string(),
        "kata sandi tidak boleh kosong atau hanya spasi"
    );
}

#[test]
fn eleven_characters_are_too_short_and_twelve_are_enough() {
    assert_eq!(
        Password::parse("sebelas-aja").unwrap_err(),
        PasswordError::TooShort
    );
    assert!(Password::parse("dua-belas-ok").is_ok());
    assert_eq!(PASSWORD_MIN_LENGTH, 12);
}
