use std::time::Duration;

use pandu_application::auth::AuthError;
use pandu_domain::StorageError;
use pandu_domain::ports::HashError;
use pandu_domain::user::RegisterError;
use pandu_testkit::auth_world::{IP, register, register_command, world};

#[tokio::test]
async fn a_failing_store_leaves_no_user_and_no_session() {
    for failure in [
        RegisterError::Storage(StorageError::Unavailable),
        RegisterError::Storage(StorageError::Corrupt("rusak".to_owned())),
    ] {
        let ports = world();
        ports.users.fail_next_register_with(failure);

        let error = register(&ports)
            .execute(register_command("budi@warung.id"))
            .await
            .unwrap_err();

        assert!(matches!(error, AuthError::Infrastructure(_)));
        assert_eq!(ports.users.accounts().len(), 1);
        assert_eq!(ports.sessions.count(), 0);
        assert_eq!(ports.tokens.issued(), 0);
    }
}

#[tokio::test]
async fn the_register_limit_is_counted_per_address_and_blocks_before_any_work() {
    let ports = world();
    ports
        .limiter
        .force_block("register-ip", Duration::from_mins(15));

    let error = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap_err();

    assert_eq!(
        error,
        AuthError::RateLimited {
            retry_after: Duration::from_mins(15)
        }
    );
    assert_eq!(ports.limiter.hits("register-ip", IP), 1);
    assert_eq!(ports.hasher.hash_calls(), 0);
    assert_eq!(ports.users.register_calls(), 0);
}

#[tokio::test]
async fn the_thirty_first_registration_from_one_address_is_blocked() {
    let ports = world();

    for index in 0..=30 {
        let result = register(&ports)
            .execute(register_command(&format!("orang{index}@warung.id")))
            .await;

        assert_eq!(result.is_err(), index == 30, "{index}");
    }
}

#[tokio::test]
async fn a_limiter_that_is_down_closes_the_door() {
    let ports = world();
    ports.limiter.fail_with(StorageError::Unavailable);

    let error = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap_err();

    assert_eq!(error, AuthError::Infrastructure(StorageError::Unavailable));
    assert_eq!(ports.users.register_calls(), 0);
}

#[tokio::test]
async fn busy_hashing_slots_ask_the_caller_to_retry_in_two_seconds() {
    let ports = world();
    ports.hasher.fail_with(HashError::Saturated);

    let error = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap_err();

    assert_eq!(
        error,
        AuthError::RateLimited {
            retry_after: Duration::from_secs(2)
        }
    );
    assert_eq!(ports.users.register_calls(), 0);
}

#[tokio::test]
async fn a_broken_hasher_is_an_internal_failure_not_a_rate_limit() {
    let ports = world();
    ports.hasher.fail_with(HashError::Failed);

    let error = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        AuthError::Infrastructure(StorageError::Corrupt(_))
    ));
}

#[tokio::test]
async fn a_session_store_that_is_down_undoes_the_account_and_surfaces_as_unavailable() {
    let ports = world();
    ports.sessions.fail_with(StorageError::Unavailable);

    let error = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap_err();

    assert_eq!(error, AuthError::Infrastructure(StorageError::Unavailable));
    assert_eq!(ports.users.accounts().len(), 1);
    assert_eq!(ports.users.register_calls(), 1);
}

#[tokio::test]
async fn a_cleanup_that_also_fails_still_reports_the_session_failure() {
    let ports = world();
    ports.sessions.fail_with(StorageError::Unavailable);
    ports
        .users
        .fail_next_read_with(StorageError::Corrupt("rusak".to_owned()));

    let error = register(&ports)
        .execute(register_command("budi@warung.id"))
        .await
        .unwrap_err();

    assert_eq!(error, AuthError::Infrastructure(StorageError::Unavailable));
    assert_eq!(ports.users.accounts().len(), 2);
}
