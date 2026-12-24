use pandu_domain::ports::{HashError, PasswordHasher};
use pandu_domain::user::Password;
use pandu_testkit::FakePasswordHasher;

fn password(text: &str) -> Password {
    Password::parse(text).unwrap()
}

#[tokio::test]
async fn a_hash_matches_only_the_password_it_came_from() {
    let hasher = FakePasswordHasher::default();

    let hash = hasher.hash(&password("kata-sandi-panjang")).await.unwrap();

    assert_eq!(hash, FakePasswordHasher::hash_of("kata-sandi-panjang"));
    assert!(
        hasher
            .verify_or_decoy(&password("kata-sandi-panjang"), Some(&hash))
            .await
            .unwrap()
    );
    assert!(
        !hasher
            .verify_or_decoy(&password("kata-sandi-lainnya"), Some(&hash))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn the_hash_never_equals_the_password() {
    let hash = FakePasswordHasher::hash_of("kata-sandi-panjang");

    assert_ne!(hash.as_str(), "kata-sandi-panjang");
}

#[tokio::test]
async fn a_missing_hash_never_matches_and_is_counted_as_a_decoy() {
    let hasher = FakePasswordHasher::default();

    let matched = hasher
        .verify_or_decoy(&password("kata-sandi-panjang"), None)
        .await
        .unwrap();

    assert!(!matched);
    assert_eq!((hasher.verify_calls(), hasher.decoy_calls()), (1, 1));
}

#[tokio::test]
async fn an_injected_failure_hits_both_operations_until_replaced() {
    let hasher = FakePasswordHasher::default();
    hasher.fail_with(HashError::Saturated);

    assert_eq!(
        hasher.hash(&password("kata-sandi-panjang")).await,
        Err(HashError::Saturated)
    );
    assert_eq!(
        hasher
            .verify_or_decoy(&password("kata-sandi-panjang"), None)
            .await,
        Err(HashError::Saturated)
    );
    hasher.fail_with(HashError::Failed);
    assert_eq!(
        hasher.hash(&password("kata-sandi-panjang")).await,
        Err(HashError::Failed)
    );
    assert_eq!((hasher.hash_calls(), hasher.verify_calls()), (2, 1));
}
