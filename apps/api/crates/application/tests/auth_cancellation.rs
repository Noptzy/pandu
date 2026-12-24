use std::time::Duration;

use pandu_application::auth::{LoginUseCase, RegisterUseCase, ResetPasswordUseCase, ResetPorts};
use pandu_domain::ports::{HashError, PasswordHasher};
use pandu_domain::user::{Email, Password, PasswordHash};
use pandu_testkit::auth_world::{EMAIL, login_command, register_command, world};
use pandu_testkit::recovery_world::{NEW_PASSWORD, request_token, reset_command};
use pandu_testkit::{SAMPLE_PASSWORD, fake_recovery_ports};
use tokio::time::timeout;

const DEADLINE: Duration = Duration::from_millis(20);

#[derive(Clone)]
struct StuckHasher;

impl PasswordHasher for StuckHasher {
    async fn hash(&self, _password: &Password) -> Result<PasswordHash, HashError> {
        std::future::pending().await
    }

    async fn verify_or_decoy(
        &self,
        _password: &Password,
        _stored: Option<&PasswordHash>,
    ) -> Result<bool, HashError> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn a_cancelled_login_leaves_no_session_and_counts_no_failure() {
    let ports = world();
    let use_case = LoginUseCase::new(
        ports.users.clone(),
        StuckHasher,
        ports.sessions.clone(),
        ports.limiter.clone(),
        ports.lockout.clone(),
        ports.tokens.clone(),
        ports.clock.clone(),
    );

    let cancelled = timeout(
        DEADLINE,
        use_case.execute(login_command(EMAIL, SAMPLE_PASSWORD)),
    )
    .await;

    assert!(cancelled.is_err());
    assert_eq!(ports.sessions.count(), 0);
    assert_eq!(ports.lockout.failures(&Email::parse(EMAIL).unwrap()), 0);
}

#[tokio::test]
async fn a_cancelled_registration_creates_nothing() {
    let ports = world();
    let use_case = RegisterUseCase::new(
        ports.users.clone(),
        StuckHasher,
        ports.sessions.clone(),
        ports.limiter.clone(),
        ports.tokens.clone(),
        ports.clock.clone(),
    );

    let cancelled = timeout(
        DEADLINE,
        use_case.execute(register_command("budi@warung.id")),
    )
    .await;

    assert!(cancelled.is_err());
    assert_eq!(ports.users.accounts().len(), 1);
    assert_eq!(ports.sessions.count(), 0);
}

#[tokio::test]
async fn a_cancelled_reset_keeps_the_token_usable() {
    let ports = fake_recovery_ports(&world());
    let token = request_token(&ports, EMAIL).await;
    let use_case = ResetPasswordUseCase::new(ResetPorts {
        users: ports.users.clone(),
        resets: ports.resets.clone(),
        hasher: StuckHasher,
        sessions: ports.sessions.clone(),
        limiter: ports.limiter.clone(),
        lockout: ports.lockout.clone(),
        clock: ports.clock.clone(),
    });

    let cancelled = timeout(
        DEADLINE,
        use_case.execute(reset_command(token.expose(), NEW_PASSWORD)),
    )
    .await;

    assert!(cancelled.is_err());
    assert!(ports.resets.used_at(&token).is_none());
}
