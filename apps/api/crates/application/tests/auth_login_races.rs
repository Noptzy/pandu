use std::time::Duration;

use pandu_application::auth::{AuthError, LoginUseCase};
use pandu_domain::ports::{HashError, LockScope, LoginLockout, PasswordHasher};
use pandu_domain::user::{Email, Password, PasswordHash};
use pandu_testkit::auth_world::{EMAIL, IP, login_command, world};
use pandu_testkit::{FakeAuthPorts, FakePasswordHasher, SAMPLE_PASSWORD};

#[derive(Clone, Copy)]
enum Meanwhile {
    PasswordChanges,
    LockLands,
}

struct SlowHasher {
    ports: FakeAuthPorts,
    meanwhile: Meanwhile,
    matches: bool,
}

impl SlowHasher {
    async fn interfere(&self) {
        let account = &self.ports.users.accounts()[0];
        match self.meanwhile {
            Meanwhile::PasswordChanges => self.ports.users.set_password_hash(
                account.user.id(),
                &FakePasswordHasher::hash_of("kata-sandi-yang-baru"),
                account.user.updated_at(),
            ),
            Meanwhile::LockLands => self
                .ports
                .lockout
                .lock(
                    account.user.email(),
                    LockScope::Client(IP),
                    Duration::from_mins(1),
                )
                .await
                .unwrap(),
        }
    }
}

impl PasswordHasher for SlowHasher {
    async fn hash(&self, password: &Password) -> Result<PasswordHash, HashError> {
        self.ports.hasher.hash(password).await
    }

    async fn verify_or_decoy(
        &self,
        _password: &Password,
        _stored: Option<&PasswordHash>,
    ) -> Result<bool, HashError> {
        self.interfere().await;
        Ok(self.matches)
    }
}

async fn attempt(ports: &FakeAuthPorts, meanwhile: Meanwhile, matches: bool) -> AuthError {
    LoginUseCase::new(
        ports.users.clone(),
        SlowHasher {
            ports: ports.clone(),
            meanwhile,
            matches,
        },
        ports.sessions.clone(),
        ports.limiter.clone(),
        ports.lockout.clone(),
        ports.tokens.clone(),
        ports.clock.clone(),
    )
    .execute(login_command(EMAIL, SAMPLE_PASSWORD))
    .await
    .unwrap_err()
}

#[tokio::test]
async fn a_password_replaced_during_the_check_leaves_no_session_behind() {
    let ports = world();

    let error = attempt(&ports, Meanwhile::PasswordChanges, true).await;

    assert_eq!(error, AuthError::InvalidCredentials);
    assert_eq!(ports.sessions.count(), 0);
}

#[tokio::test]
async fn a_failure_that_lands_after_the_lock_is_not_counted() {
    let ports = world();

    let error = attempt(&ports, Meanwhile::LockLands, false).await;

    assert_eq!(error, AuthError::InvalidCredentials);
    let email = Email::parse(EMAIL).unwrap();
    assert_eq!(ports.lockout.failures(&email), 0);
    assert_eq!(ports.lockout.account_failures(&email), 0);
}
