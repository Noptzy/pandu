use chrono::TimeDelta;
use pandu_application::auth::AuthError;
use pandu_testkit::auth_world::EMAIL;
use pandu_testkit::recovery_world::{NEW_PASSWORD, request_token, reset, reset_command, world};
use pandu_testkit::{FakePasswordHasher, FakeRecoveryPorts, FakeTokenGenerator};

fn stored_hash(ports: &FakeRecoveryPorts, index: usize) -> pandu_domain::user::PasswordHash {
    ports.users.accounts()[index].user.password_hash().clone()
}

#[tokio::test]
async fn the_token_works_exactly_once() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await
        .unwrap();

    let again = reset(&ports)
        .execute(reset_command(token.expose(), "sandi-lain-yang-panjang"))
        .await;

    assert_eq!(again, Err(AuthError::InvalidResetToken));
    assert_eq!(
        stored_hash(&ports, 0),
        FakePasswordHasher::hash_of(NEW_PASSWORD)
    );
}

#[tokio::test]
async fn the_token_is_valid_until_exactly_thirty_minutes_and_not_a_moment_longer() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    ports
        .clock
        .advance(TimeDelta::minutes(30) - TimeDelta::seconds(1));
    let almost = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;
    let (_, late) = world();
    let late_token = request_token(&late, EMAIL).await;
    late.clock.advance(TimeDelta::minutes(30));

    let expired = reset(&late)
        .execute(reset_command(late_token.expose(), NEW_PASSWORD))
        .await;

    assert!(almost.is_ok());
    assert_eq!(expired, Err(AuthError::InvalidResetToken));
    assert_eq!(
        stored_hash(&late, 0),
        FakePasswordHasher::hash_of("kata-sandi-panjang")
    );
}

#[tokio::test]
async fn an_unknown_or_malformed_token_is_the_same_invalid_error() {
    let (_, ports) = world();
    request_token(&ports, EMAIL).await;
    let unknown = FakeTokenGenerator::reset(99);
    let too_long = "a".repeat(44);

    for raw in [
        unknown.expose(),
        "",
        "   ",
        "pendek",
        "bukan base64 !!",
        too_long.as_str(),
    ] {
        let result = reset(&ports)
            .execute(reset_command(raw, NEW_PASSWORD))
            .await;

        assert_eq!(result, Err(AuthError::InvalidResetToken), "{raw:?}");
    }
    assert_eq!(ports.hasher.hash_calls(), 0);
}

#[tokio::test]
async fn a_token_only_changes_the_password_of_the_user_it_was_issued_to() {
    let (auth, ports) = world();
    let budi = pandu_testkit::sample_account("budi@warung.id", "Warung Budi");
    let _ = auth.users.clone().with_account(budi.clone());
    let ranis_token = request_token(&ports, EMAIL).await;
    let budis_token = request_token(&ports, "budi@warung.id").await;

    reset(&ports)
        .execute(reset_command(ranis_token.expose(), NEW_PASSWORD))
        .await
        .unwrap();

    assert_eq!(
        stored_hash(&ports, 0),
        FakePasswordHasher::hash_of(NEW_PASSWORD)
    );
    assert_eq!(stored_hash(&ports, 1), budi.user.password_hash().clone());
    assert!(ports.resets.used_at(&budis_token).is_none());
}

#[tokio::test]
async fn a_token_cancelled_by_a_newer_request_no_longer_works() {
    let (_, ports) = world();
    let old = request_token(&ports, EMAIL).await;
    let newer = request_token(&ports, EMAIL).await;

    let with_old = reset(&ports)
        .execute(reset_command(old.expose(), NEW_PASSWORD))
        .await;
    let with_new = reset(&ports)
        .execute(reset_command(newer.expose(), NEW_PASSWORD))
        .await;

    assert_eq!(with_old, Err(AuthError::InvalidResetToken));
    assert!(with_new.is_ok());
}
