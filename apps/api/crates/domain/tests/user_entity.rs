use chrono::{DateTime, Duration, TimeZone, Utc};
use pandu_domain::user::{Email, PasswordHash, PasswordHashError, PersonName, User};
use uuid::Uuid;

fn moment() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 18, 9, 30, 0)
        .single()
        .expect("valid instant")
}

fn hash(text: &str) -> PasswordHash {
    PasswordHash::new(text).expect("hash is not blank")
}

fn person(text: &str) -> PersonName {
    PersonName::parse(text).expect("valid name")
}

fn email(text: &str) -> Email {
    Email::parse(text).expect("valid email")
}

fn registered_user() -> User {
    User::register(
        Uuid::from_u128(1),
        person("Rani Lestari"),
        email("Rani@KopiSenja.id"),
        hash("$argon2id$v=19$hash-one"),
        moment(),
    )
}

#[test]
fn registering_sets_both_timestamps_to_the_same_instant() {
    let user = registered_user();
    assert_eq!(user.created_at(), moment());
    assert_eq!(user.updated_at(), moment());
}

#[test]
fn registering_keeps_id_email_and_hash() {
    let user = registered_user();
    assert_eq!(user.id(), Uuid::from_u128(1));
    assert_eq!(user.email().as_str(), "Rani@KopiSenja.id");
    assert_eq!(user.email().normalized(), "rani@kopisenja.id");
    assert_eq!(user.password_hash().as_str(), "$argon2id$v=19$hash-one");
}

#[test]
fn restoring_keeps_distinct_timestamps() {
    let later = moment() + Duration::days(3);
    let user = User::restore(
        Uuid::from_u128(2),
        person("Budi"),
        email("a@b.co"),
        hash("hash"),
        moment(),
        later,
    );
    assert_eq!(user.created_at(), moment());
    assert_eq!(user.updated_at(), later);
}

#[test]
fn changing_the_password_replaces_the_hash_and_touches_updated_at_only() {
    let mut user = registered_user();
    let later = moment() + Duration::hours(2);
    user.change_password_hash(hash("$argon2id$v=19$hash-two"), later);
    assert_eq!(user.password_hash().as_str(), "$argon2id$v=19$hash-two");
    assert_eq!(user.updated_at(), later);
    assert_eq!(user.created_at(), moment());
    assert_eq!(user.id(), Uuid::from_u128(1));
    assert_eq!(user.email().as_str(), "Rani@KopiSenja.id");
}

#[test]
fn users_with_emails_differing_in_case_compare_equal() {
    let first = User::register(
        Uuid::from_u128(1),
        person("Rani Lestari"),
        email("RANI@kopisenja.id"),
        hash("h"),
        moment(),
    );
    let second = User::register(
        Uuid::from_u128(1),
        person("Rani Lestari"),
        email("rani@KOPISENJA.ID"),
        hash("h"),
        moment(),
    );
    assert_eq!(first, second);
}

#[test]
fn users_with_different_hashes_are_different() {
    let first = User::register(
        Uuid::from_u128(1),
        person("Budi"),
        email("a@b.co"),
        hash("one"),
        moment(),
    );
    let second = User::register(
        Uuid::from_u128(1),
        person("Budi"),
        email("a@b.co"),
        hash("two"),
        moment(),
    );
    assert_ne!(first, second);
}

#[test]
fn debug_of_a_user_never_shows_the_password_hash() {
    let user = registered_user();
    let shown = format!("{user:?}");
    assert!(!shown.contains("argon2id"));
    assert!(!shown.contains("hash-one"));
    assert!(shown.contains("PasswordHash(***)"));
    assert!(!format!("{user:#?}").contains("hash-one"));
}

#[test]
fn password_hash_rejects_empty_and_blank_values() {
    for raw in ["", " ", "\t\n"] {
        assert_eq!(
            PasswordHash::new(raw).unwrap_err(),
            PasswordHashError,
            "{raw:?}"
        );
    }
}

#[test]
fn password_hash_keeps_the_encoded_value_exactly() {
    let encoded = "$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA";
    assert_eq!(hash(encoded).as_str(), encoded);
}

#[test]
fn password_hash_error_message_is_indonesian() {
    assert_eq!(
        PasswordHashError.to_string(),
        "hash kata sandi tidak boleh kosong"
    );
}

#[test]
fn registering_keeps_the_name_and_its_first_word() {
    let user = registered_user();
    assert_eq!(user.name().as_str(), "Rani Lestari");
    assert_eq!(user.name().first_name(), "Rani");
}

#[test]
fn changing_the_password_keeps_the_name() {
    let mut user = registered_user();
    user.change_password_hash(hash("other"), moment() + Duration::hours(1));
    assert_eq!(user.name().as_str(), "Rani Lestari");
}

#[test]
fn users_with_different_names_are_different() {
    let first = User::register(
        Uuid::from_u128(1),
        person("Rani Lestari"),
        email("a@b.co"),
        hash("h"),
        moment(),
    );
    let second = User::register(
        Uuid::from_u128(1),
        person("Rina Lestari"),
        email("a@b.co"),
        hash("h"),
        moment(),
    );
    assert_ne!(first, second);
}
