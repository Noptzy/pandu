use pandu_infrastructure::auth::argon2_parameters::{
    ITERATIONS, KEY_BYTES, MEMORY_KIB, PARALLELISM, SALT_BYTES, hash_blocking, verify_blocking,
};

fn fields(encoded: &str) -> Vec<&str> {
    encoded.split('$').collect()
}

#[test]
fn the_parameters_are_the_owasp_minimum() {
    assert_eq!(MEMORY_KIB, 19 * 1024);
    assert_eq!(ITERATIONS, 2);
    assert_eq!(PARALLELISM, 1);
    assert_eq!(KEY_BYTES, 32);
    assert_eq!(SALT_BYTES, 16);
}

#[test]
fn the_encoded_hash_is_argon2id_with_those_parameters_a_sixteen_byte_salt_and_a_thirty_two_byte_key()
 {
    let encoded = hash_blocking("kata-sandi-panjang").unwrap();

    let parts = fields(&encoded);
    assert_eq!(parts[1], "argon2id");
    assert_eq!(parts[2], "v=19");
    assert_eq!(parts[3], "m=19456,t=2,p=1");
    assert_eq!(parts[4].len(), 22);
    assert_eq!(parts[5].len(), 43);
    assert!(!encoded.contains("kata-sandi-panjang"));
}

#[test]
fn the_same_password_hashes_differently_each_time_but_always_verifies() {
    let first = hash_blocking("kata-sandi-panjang").unwrap();
    let second = hash_blocking("kata-sandi-panjang").unwrap();

    assert_ne!(first, second);
    assert!(verify_blocking("kata-sandi-panjang", &first));
    assert!(verify_blocking("kata-sandi-panjang", &second));
}

#[test]
fn a_different_password_does_not_verify() {
    let encoded = hash_blocking("kata-sandi-panjang").unwrap();

    for wrong in ["kata-sandi-panjanG", "kata-sandi-panjang ", "", "x"] {
        assert!(!verify_blocking(wrong, &encoded), "{wrong:?}");
    }
}

#[test]
fn unicode_emoji_and_very_long_passwords_round_trip_exactly() {
    for secret in ["kata sandi 🍜 Ñandú", &"é".repeat(128), "  spasi di tepi  "] {
        let encoded = hash_blocking(secret).unwrap();

        assert!(verify_blocking(secret, &encoded), "{secret:?}");
    }
}

#[test]
fn spaces_at_the_edges_are_part_of_the_password() {
    let encoded = hash_blocking("  spasi di tepi  ").unwrap();

    assert!(!verify_blocking("spasi di tepi", &encoded));
}

#[test]
fn malformed_stored_hashes_never_verify_and_never_panic() {
    for encoded in [
        "",
        "kata-sandi-panjang",
        "$argon2id$",
        "$argon2id$v=19$m=19456,t=2,p=1$",
        "$argon2id$v=19$m=19456,t=2,p=1$!!!$!!!",
        "$unknown$v=1$m=1,t=1,p=1$c2FsdA$aGFzaA",
        "$argon2id$v=19$m=4294967295,t=2,p=1$c2FsdHNhbHRzYWx0$aGFzaGhhc2g",
    ] {
        assert!(
            !verify_blocking("kata-sandi-panjang", encoded),
            "{encoded:?}"
        );
    }
}
