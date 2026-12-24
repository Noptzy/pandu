use std::time::Duration;

use pandu_application::auth::AuthError;
use pandu_application::auth::hashing::{hash_password, verify_password};
use pandu_domain::StorageError;
use pandu_domain::ports::HashError;
use pandu_domain::user::Password;
use pandu_testkit::FakePasswordHasher;

fn password() -> Password {
    Password::parse("kata-sandi-panjang").unwrap()
}

#[tokio::test]
async fn hashes_and_verifies_through_the_port() {
    let hasher = FakePasswordHasher::default();

    let hash = hash_password(&hasher, &password()).await.unwrap();

    assert!(
        verify_password(&hasher, &password(), Some(&hash))
            .await
            .unwrap()
    );
    let other = Password::parse("kata-sandi-lainnya").unwrap();
    assert!(!verify_password(&hasher, &other, Some(&hash)).await.unwrap());
}

#[tokio::test]
async fn verifying_without_a_stored_hash_runs_a_decoy_and_never_matches() {
    let hasher = FakePasswordHasher::default();

    let matched = verify_password(&hasher, &password(), None).await.unwrap();

    assert!(!matched);
    assert_eq!(hasher.decoy_calls(), 1);
}

#[tokio::test]
async fn busy_slots_become_a_two_second_rate_limit() {
    let hasher = FakePasswordHasher::default();
    hasher.fail_with(HashError::Saturated);
    let expected = AuthError::RateLimited {
        retry_after: Duration::from_secs(2),
    };

    assert_eq!(
        hash_password(&hasher, &password()).await,
        Err(expected.clone())
    );
    assert_eq!(
        verify_password(&hasher, &password(), None).await,
        Err(expected)
    );
}

#[tokio::test]
async fn a_failed_hasher_is_internal_and_does_not_leak_its_reason() {
    let hasher = FakePasswordHasher::default();
    hasher.fail_with(HashError::Failed);

    let result = hash_password(&hasher, &password()).await;

    assert!(matches!(
        result,
        Err(AuthError::Infrastructure(StorageError::Corrupt(_)))
    ));
}
