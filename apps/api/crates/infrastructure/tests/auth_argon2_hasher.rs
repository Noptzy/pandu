use pandu_domain::ports::{HashError, PasswordHasher};
use pandu_domain::user::Password;
use pandu_infrastructure::auth::Argon2Hasher;

fn password(text: &str) -> Password {
    Password::parse(text).unwrap()
}

#[tokio::test]
async fn hashes_and_verifies_a_password() {
    let hasher = Argon2Hasher::new(Some(1)).await.unwrap();

    let hash = hasher.hash(&password("kata-sandi-panjang")).await.unwrap();

    assert!(hash.as_str().starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert!(
        hasher
            .verify_or_decoy(&password("kata-sandi-panjang"), Some(&hash))
            .await
            .unwrap()
    );
    assert!(
        !hasher
            .verify_or_decoy(&password("kata-sandi-salah!"), Some(&hash))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn without_a_stored_hash_it_pays_for_a_decoy_and_never_matches() {
    let hasher = Argon2Hasher::new(Some(1)).await.unwrap();

    let started = std::time::Instant::now();
    let matched = hasher
        .verify_or_decoy(
            &password("kata sandi pengecoh untuk menyamakan waktu"),
            None,
        )
        .await
        .unwrap();

    assert!(!matched);
    assert!(started.elapsed() > std::time::Duration::from_millis(20));
}

#[tokio::test]
async fn a_stored_hash_that_cannot_be_read_is_a_fault_not_a_wrong_password() {
    let hasher = Argon2Hasher::new(Some(1)).await.unwrap();
    let broken = pandu_domain::user::PasswordHash::new("bukan-hash").unwrap();

    let outcome = hasher
        .verify_or_decoy(&password("kata-sandi-panjang"), Some(&broken))
        .await;

    assert_eq!(outcome, Err(pandu_domain::ports::HashError::Failed));
}

#[tokio::test]
async fn a_burst_beyond_the_slots_is_turned_away_with_saturated_not_queued_forever() {
    let hasher = Argon2Hasher::new(Some(1)).await.unwrap();
    let mut tasks = Vec::new();
    for _ in 0..12 {
        let hasher = hasher.clone();
        tasks.push(tokio::spawn(async move {
            hasher.hash(&password("kata-sandi-panjang")).await
        }));
    }

    let mut outcomes = Vec::new();
    for task in tasks {
        outcomes.push(task.await.unwrap());
    }

    assert!(outcomes.iter().any(Result::is_ok));
    assert!(
        outcomes
            .iter()
            .any(|outcome| matches!(outcome, Err(HashError::Saturated)))
    );
}
