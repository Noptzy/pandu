use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use chrono::{DateTime, Utc};
use pandu_application::auth::{AuthError, ResetPasswordUseCase, ResetPorts};
use pandu_domain::StorageError;
use pandu_domain::ports::Clock;
use pandu_domain::session::{Session, SessionStore, SessionToken};
use pandu_domain::user::{PasswordHash, PasswordResetRepository, ResetToken};
use pandu_testkit::auth_world::EMAIL;
use pandu_testkit::recovery_world::{NEW_PASSWORD, request_token, reset_command, world};
use pandu_testkit::{FakeRecoveryPorts, FakeSessionStore, FakeTokenGenerator};
use uuid::Uuid;

#[derive(Clone)]
struct RacingResets {
    ports: FakeRecoveryPorts,
    lose_the_token: bool,
}

impl PasswordResetRepository for RacingResets {
    async fn issue(
        &self,
        user_id: Uuid,
        token: &ResetToken,
        issued_at: DateTime<Utc>,
        expires_at: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        let resets = &self.ports.resets;
        resets.issue(user_id, token, issued_at, expires_at).await
    }

    async fn find_pending(
        &self,
        token: &ResetToken,
        now: DateTime<Utc>,
    ) -> Result<Option<Uuid>, StorageError> {
        self.ports.resets.find_pending(token, now).await
    }

    async fn redeem(
        &self,
        token: &ResetToken,
        password_hash: &PasswordHash,
        notice_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<Option<Uuid>, StorageError> {
        sign_in(&self.ports, 2);
        if self.lose_the_token {
            return Ok(None);
        }
        self.ports
            .resets
            .redeem(token, password_hash, notice_id, now)
            .await
    }
}

#[derive(Clone)]
struct FlakyRevoke {
    inner: FakeSessionStore,
    calls: Arc<AtomicUsize>,
}

impl SessionStore for FlakyRevoke {
    async fn create(
        &self,
        token: &SessionToken,
        session: &Session,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        self.inner.create(token, session, time_to_live).await
    }

    async fn find(&self, token: &SessionToken) -> Result<Option<Session>, StorageError> {
        self.inner.find(token).await
    }

    async fn touch(
        &self,
        token: &SessionToken,
        active_at: DateTime<Utc>,
        time_to_live: Duration,
    ) -> Result<(), StorageError> {
        self.inner.touch(token, active_at, time_to_live).await
    }

    async fn revoke(&self, token: &SessionToken) -> Result<(), StorageError> {
        self.inner.revoke(token).await
    }

    async fn revoke_all(&self, user_id: Uuid) -> Result<(), StorageError> {
        if self.calls.fetch_add(1, Ordering::SeqCst) == 1 {
            return Err(StorageError::Unavailable);
        }
        self.inner.revoke_all(user_id).await
    }
}

fn sign_in(ports: &FakeRecoveryPorts, number: usize) {
    let account = &ports.users.accounts()[0];
    let session = Session::start(account.user.id(), account.business.id(), ports.clock.now());
    ports.sessions.seed(
        &FakeTokenGenerator::token(number),
        session,
        Duration::from_mins(30),
    );
}

async fn run(ports: &FakeRecoveryPorts, lose_the_token: bool) -> (Result<(), AuthError>, usize) {
    let token = request_token(ports, EMAIL).await;
    let calls = Arc::new(AtomicUsize::new(0));
    let use_case = ResetPasswordUseCase::new(ResetPorts {
        users: ports.users.clone(),
        resets: RacingResets {
            ports: ports.clone(),
            lose_the_token,
        },
        hasher: ports.hasher.clone(),
        sessions: FlakyRevoke {
            inner: ports.sessions.clone(),
            calls: Arc::clone(&calls),
        },
        limiter: ports.limiter.clone(),
        lockout: ports.lockout.clone(),
        clock: ports.clock.clone(),
    });
    let result = use_case
        .execute(reset_command(token.expose(), NEW_PASSWORD))
        .await;
    (result, calls.load(Ordering::SeqCst))
}

#[tokio::test]
async fn a_session_born_between_the_revoke_and_the_swap_dies_even_after_one_failed_revoke() {
    let (_, ports) = world();
    sign_in(&ports, 1);

    let (result, revokes) = run(&ports, false).await;

    assert!(result.is_ok());
    assert_eq!(revokes, 3);
    assert_eq!(ports.sessions.count(), 0);
}

#[tokio::test]
async fn a_token_lost_after_the_revoke_reports_an_invalid_link_and_nothing_else_happens() {
    let (_, ports) = world();
    sign_in(&ports, 1);

    let (result, revokes) = run(&ports, true).await;

    assert_eq!(result, Err(AuthError::InvalidResetToken));
    assert_eq!(revokes, 1);
    assert!(ports.sessions.get(&FakeTokenGenerator::token(1)).is_none());
    assert!(ports.sessions.get(&FakeTokenGenerator::token(2)).is_some());
}
