use pandu_infrastructure::auth::digest::sha256_hex;

#[test]
fn matches_the_published_sha256_test_vectors() {
    assert_eq!(
        sha256_hex(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn always_gives_sixty_four_lowercase_hex_characters() {
    for text in ["", "a", "🍜", &"x".repeat(100_000), "rani@kopi.id"] {
        let digest = sha256_hex(text);

        assert_eq!(digest.len(), 64);
        assert!(
            digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        );
    }
}

#[test]
fn a_tiny_change_gives_a_different_digest() {
    assert_ne!(sha256_hex("rani@kopi.id"), sha256_hex("rani@kopi.ie"));
    assert_eq!(sha256_hex("sama"), sha256_hex("sama"));
}
