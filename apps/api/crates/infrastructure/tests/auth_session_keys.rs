use pandu_domain::session::SessionToken;
use pandu_infrastructure::auth::digest::sha256_hex;
use pandu_infrastructure::auth::session_keys::{SESSION_KEY_PREFIX, session_key, token_digest};

fn token(fill: char) -> SessionToken {
    SessionToken::parse(&fill.to_string().repeat(43)).unwrap()
}

#[test]
fn the_digest_is_the_sha256_of_the_token_and_never_the_token() {
    let secret = token('a');

    let digest = token_digest(&secret);

    assert_eq!(digest, sha256_hex("a".repeat(43)));
    assert!(!digest.contains("aaaaaaaa"));
}

#[test]
fn the_session_key_holds_only_the_digest() {
    let digest = token_digest(&token('b'));

    let key = session_key(&digest);

    assert_eq!(key, format!("{SESSION_KEY_PREFIX}{digest}"));
    assert!(key.starts_with("pandu:session:v2:"));
    assert!(!key.contains(&"b".repeat(43)));
}

#[test]
fn different_tokens_have_different_keys() {
    assert_ne!(
        session_key(&token_digest(&token('a'))),
        session_key(&token_digest(&token('b')))
    );
}
