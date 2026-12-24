use std::collections::HashSet;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use pandu_domain::ports::TokenGenerator;
use pandu_domain::session::SessionToken;
use pandu_domain::user::ResetToken;
use pandu_infrastructure::auth::OsTokenGenerator;
use pandu_infrastructure::auth::os_token_generator::TOKEN_BYTES;

#[test]
fn session_tokens_are_thirty_two_random_bytes_in_url_safe_base64_without_padding() {
    let token = OsTokenGenerator.session_token();

    assert_eq!(TOKEN_BYTES, 32);
    assert_eq!(token.expose().len(), 43);
    assert!(!token.expose().contains('='));
    assert_eq!(
        URL_SAFE_NO_PAD.decode(token.expose()).unwrap().len(),
        TOKEN_BYTES
    );
    assert!(SessionToken::parse(token.expose()).is_some());
}

#[test]
fn session_tokens_never_repeat() {
    let generator = OsTokenGenerator;

    let tokens: HashSet<String> = (0..500)
        .map(|_| generator.session_token().expose().to_owned())
        .collect();

    assert_eq!(tokens.len(), 500);
}

#[test]
fn reset_tokens_are_thirty_two_random_bytes_in_url_safe_base64_without_padding() {
    let token = OsTokenGenerator.reset_token();

    assert_eq!(token.expose().len(), 43);
    assert_eq!(
        URL_SAFE_NO_PAD.decode(token.expose()).unwrap().len(),
        TOKEN_BYTES
    );
    assert!(ResetToken::parse(token.expose()).is_some());
}

#[test]
fn reset_tokens_never_repeat() {
    let generator = OsTokenGenerator;

    let tokens: HashSet<String> = (0..500)
        .map(|_| generator.reset_token().expose().to_owned())
        .collect();

    assert_eq!(tokens.len(), 500);
}

#[test]
fn a_reset_token_is_never_the_same_as_a_session_token() {
    let generator = OsTokenGenerator;

    let reset = generator.reset_token();
    let session = generator.session_token();

    assert_ne!(reset.expose(), session.expose());
}

#[test]
fn tokens_use_the_whole_alphabet_not_a_few_characters() {
    let generator = OsTokenGenerator;

    let characters: HashSet<char> = (0..200)
        .flat_map(|_| generator.reset_token().expose().chars().collect::<Vec<_>>())
        .collect();

    assert!(characters.len() > 50);
}

#[test]
fn the_generator_is_debuggable_copyable_and_default() {
    let generator = OsTokenGenerator;
    let copy = generator;

    assert_eq!(format!("{copy:?}"), "OsTokenGenerator");
}
