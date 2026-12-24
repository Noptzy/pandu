use std::collections::HashSet;

use pandu_domain::user::{EMAIL_MAX_LENGTH, Email, EmailError};

fn email_of_length(length: usize) -> String {
    let suffix = "@toko.id";
    format!("{}{suffix}", "a".repeat(length - suffix.len()))
}

#[test]
fn accepts_a_plain_address() {
    let email = Email::parse("rani@kopisenja.id").expect("valid");
    assert_eq!(email.as_str(), "rani@kopisenja.id");
    assert_eq!(email.normalized(), "rani@kopisenja.id");
}

#[test]
fn trims_surrounding_whitespace() {
    let email = Email::parse("  \t rani@kopisenja.id \n").expect("valid");
    assert_eq!(email.as_str(), "rani@kopisenja.id");
}

#[test]
fn keeps_the_given_case_but_normalizes_for_comparison() {
    let email = Email::parse("Rani.Lestari@KopiSenja.ID").expect("valid");
    assert_eq!(email.as_str(), "Rani.Lestari@KopiSenja.ID");
    assert_eq!(email.normalized(), "rani.lestari@kopisenja.id");
}

#[test]
fn addresses_differing_only_in_case_are_equal() {
    let upper = Email::parse("RANI@KOPISENJA.ID").expect("valid");
    let lower = Email::parse("rani@kopisenja.id").expect("valid");
    assert_eq!(upper, lower);
}

#[test]
fn addresses_differing_only_in_case_collapse_in_a_hash_set() {
    let mut seen = HashSet::new();
    seen.insert(Email::parse("Rani@Kopisenja.id").expect("valid"));
    seen.insert(Email::parse("rani@kopisenja.id").expect("valid"));
    assert_eq!(seen.len(), 1);
}

#[test]
fn different_addresses_are_not_equal() {
    let first = Email::parse("rani@kopisenja.id").expect("valid");
    let second = Email::parse("rina@kopisenja.id").expect("valid");
    assert_ne!(first, second);
}

#[test]
fn accepts_plus_tag_dots_hyphens_and_subdomains() {
    for raw in [
        "rani+toko@mail.kopi-senja.co.id",
        "r.a.n.i@kopisenja.id",
        "a@b.co",
        "o'brien@kopisenja.id",
    ] {
        assert!(Email::parse(raw).is_ok(), "{raw}");
    }
}

#[test]
fn rejects_empty_and_whitespace_only() {
    for raw in ["", " ", "\t\n  "] {
        assert_eq!(Email::parse(raw).unwrap_err(), EmailError::Empty, "{raw:?}");
    }
}

#[test]
fn rejects_missing_or_repeated_at_sign() {
    for raw in [
        "rani.kopisenja.id",
        "@kopisenja.id",
        "rani@",
        "a@@b.id",
        "a@b@c.id",
    ] {
        assert_eq!(Email::parse(raw).unwrap_err(), EmailError::Invalid, "{raw}");
    }
}

#[test]
fn rejects_bad_local_parts() {
    for raw in [
        ".rani@kopisenja.id",
        "rani.@kopisenja.id",
        "ra..ni@kopisenja.id",
        "ra ni@kopisenja.id",
        "ra\"ni@kopisenja.id",
    ] {
        assert_eq!(Email::parse(raw).unwrap_err(), EmailError::Invalid, "{raw}");
    }
}

#[test]
fn rejects_bad_domains() {
    for raw in [
        "rani@kopisenja",
        "rani@.id",
        "rani@kopisenja.",
        "rani@kopi..senja.id",
        "rani@-kopi.id",
        "rani@kopi-.id",
        "rani@kopi_senja.id",
        "rani@kopisenja.i",
        "rani@192.168.0.1",
        "rani@kopisenja.123",
        "rani@[192.168.0.1]",
    ] {
        assert_eq!(Email::parse(raw).unwrap_err(), EmailError::Invalid, "{raw}");
    }
}

#[test]
fn rejects_non_ascii_so_case_folding_matches_the_database() {
    for raw in [
        "räni@kopisenja.id",
        "rani@kopisenja.idé",
        "ｒani@kopisenja.id",
        "rani@kopİsenja.id",
        "咖啡@kopisenja.id",
    ] {
        assert_eq!(Email::parse(raw).unwrap_err(), EmailError::Invalid, "{raw}");
    }
}

#[test]
fn rejects_embedded_whitespace_and_control_characters() {
    for raw in [
        "rani@kopi senja.id",
        "rani@kopisenja.id\u{0}",
        "ra\nni@kopisenja.id",
    ] {
        assert_eq!(
            Email::parse(raw).unwrap_err(),
            EmailError::Invalid,
            "{raw:?}"
        );
    }
}

#[test]
fn accepts_exactly_the_maximum_length() {
    let raw = format!("{}@{}.id", "a".repeat(64), "b".repeat(63));
    assert!(raw.len() <= EMAIL_MAX_LENGTH);
    assert!(Email::parse(&raw).is_ok());
    let longest = format!(
        "{}@{}.{}.{}.id",
        "a".repeat(64),
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(58)
    );
    assert_eq!(longest.chars().count(), EMAIL_MAX_LENGTH);
    assert!(Email::parse(&longest).is_ok());
}

#[test]
fn rejects_one_character_over_the_maximum_length() {
    let longest = format!(
        "{}@{}.{}.{}.id",
        "a".repeat(64),
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(59)
    );
    assert_eq!(longest.chars().count(), EMAIL_MAX_LENGTH + 1);
    assert_eq!(Email::parse(&longest).unwrap_err(), EmailError::TooLong);
}

#[test]
fn rejects_very_long_input_as_too_long() {
    let raw = email_of_length(5_000);
    assert_eq!(Email::parse(&raw).unwrap_err(), EmailError::TooLong);
}

#[test]
fn rejects_local_part_over_64_characters() {
    let raw = format!("{}@kopisenja.id", "a".repeat(65));
    assert_eq!(Email::parse(&raw).unwrap_err(), EmailError::Invalid);
}

#[test]
fn rejects_domain_label_over_63_characters() {
    let raw = format!("rani@{}.id", "a".repeat(64));
    assert_eq!(Email::parse(&raw).unwrap_err(), EmailError::Invalid);
}

#[test]
fn error_messages_are_indonesian_and_plain() {
    assert_eq!(EmailError::Empty.to_string(), "email tidak boleh kosong");
    assert_eq!(EmailError::Invalid.to_string(), "format email tidak valid");
    assert_eq!(
        EmailError::TooLong.to_string(),
        "email terlalu panjang, maksimal 254 karakter"
    );
}
