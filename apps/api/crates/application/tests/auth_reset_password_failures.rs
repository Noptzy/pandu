use pandu_application::auth::limits::RESET_PER_IP;
use pandu_application::auth::{AuthError, InvalidInput};
use pandu_domain::StorageError;
use pandu_domain::ports::HashError;
use pandu_domain::user::PasswordError;
use pandu_testkit::auth_world::EMAIL;
use pandu_testkit::recovery_world::{NEW_PASSWORD, request_token, reset, reset_command, world};
use pandu_testkit::{FakePasswordHasher, FakeRecoveryPorts};

fn untouched(ports: &FakeRecoveryPorts) {
    assert_eq!(
        *ports.users.accounts()[0].user.password_hash(),
        FakePasswordHasher::hash_of("kata-sandi-panjang")
    );
}

fn invalid_password(error: PasswordError) -> AuthError {
    AuthError::InvalidInput(vec![InvalidInput::Password(error)])
}

#[tokio::test]
async fn a_password_that_breaks_the_rules_is_rejected_and_the_token_stays_usable() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    let cases = [
        ("", PasswordError::Blank),
        ("            ", PasswordError::Blank),
        ("pendek", PasswordError::TooShort),
        ("sebelas-aaa", PasswordError::TooShort),
        (&"a".repeat(129), PasswordError::TooLong),
    ];

    for (password, error) in cases {
        let result = reset(&ports)
            .execute(reset_command(token.expose(), password))
            .await;

        assert_eq!(result, Err(invalid_password(error)), "{password:?}");
    }

    untouched(&ports);
    assert!(ports.resets.used_at(&token).is_none());
    assert_eq!(ports.hasher.hash_calls(), 0);
}

#[tokio::test]
async fn the_length_limits_are_twelve_and_one_hundred_twenty_eight_characters() {
    for password in ["dua-belas-ok", &"x".repeat(128), &"ñ".repeat(12)] {
        let (_, ports) = world();
        let token = request_token(&ports, EMAIL).await;

        let result = reset(&ports)
            .execute(reset_command(token.expose(), password))
            .await;

        assert!(result.is_ok(), "{password}");
    }
}

#[tokio::test]
async fn the_password_is_validated_before_the_token_so_a_short_one_never_burns_it() {
    let (_, ports) = world();

    let result = reset(&ports)
        .execute(reset_command("token-palsu", "pendek"))
        .await;

    assert_eq!(result, Err(invalid_password(PasswordError::TooShort)));
}

#[tokio::test]
async fn the_ip_limit_stops_the_attempt_and_leaves_the_token_alone() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    ports
        .limiter
        .force_block(RESET_PER_IP.bucket, std::time::Duration::from_mins(3));

    let result = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert!(matches!(result, Err(AuthError::RateLimited { .. })));
    assert!(ports.resets.used_at(&token).is_none());
    untouched(&ports);
}

#[tokio::test]
async fn a_busy_hasher_answers_rate_limited_and_changes_nothing() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    ports.hasher.fail_with(HashError::Saturated);

    let result = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert!(matches!(result, Err(AuthError::RateLimited { .. })));
    assert!(ports.resets.used_at(&token).is_none());
    untouched(&ports);
}

#[tokio::test]
async fn a_session_store_outage_changes_nothing_and_the_token_survives_for_a_retry() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    ports.sessions.fail_with(StorageError::Unavailable);

    let result = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert_eq!(
        result,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
    assert!(ports.resets.used_at(&token).is_none());
    untouched(&ports);
}

#[tokio::test]
async fn a_lockout_store_outage_after_the_swap_still_reports_success() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    ports.lockout.fail_with(StorageError::Unavailable);

    let result = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert!(result.is_ok());
    assert!(ports.resets.used_at(&token).is_some());
}

#[tokio::test]
async fn a_failing_token_lookup_or_redeem_is_an_infrastructure_error_and_changes_nothing() {
    let (_, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    ports.resets.fail_next_with(StorageError::Unavailable);

    let lookup = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert_eq!(
        lookup,
        Err(AuthError::Infrastructure(StorageError::Unavailable))
    );
    untouched(&ports);
    assert!(ports.resets.used_at(&token).is_none());
}

#[tokio::test]
async fn a_user_that_vanished_after_the_token_was_issued_gets_the_invalid_token_error() {
    let (auth, ports) = world();
    let token = request_token(&ports, EMAIL).await;
    let business = ports.users.accounts()[0].business.clone();
    pandu_domain::business::BusinessRepository::delete_with_account(&auth.users, &business)
        .await
        .unwrap();

    let result = reset(&ports)
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;

    assert_eq!(result, Err(AuthError::InvalidResetToken));
}
