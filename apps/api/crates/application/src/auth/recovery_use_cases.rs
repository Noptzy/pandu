use pandu_domain::ports::{Clock, EmailOutbox, LoginLockout, PasswordHasher, RateLimiter};
use pandu_domain::session::SessionStore;
use pandu_domain::user::{PasswordResetRepository, UserRepository};

use super::catalog::AuthFuture;
use super::commands::{ForgotPasswordCommand, ResetPasswordCommand};
use super::recovery_catalog::RecoveryCatalog;
use super::recovery_ports::RecoveryPorts;
use super::reset_ports::ResetPorts;
use super::use_cases::{ForgotPasswordUseCase, ResetPasswordUseCase};

pub struct RecoveryUseCases<U, P, O, H, S, R, L, C> {
    forgot: ForgotPasswordUseCase<O, R, C>,
    reset: ResetPasswordUseCase<U, P, H, S, R, L, C>,
}

impl<U, P, O, H, S, R, L, C> RecoveryUseCases<U, P, O, H, S, R, L, C>
where
    U: UserRepository,
    P: PasswordResetRepository,
    O: EmailOutbox,
    H: PasswordHasher,
    S: SessionStore,
    R: RateLimiter + Clone,
    L: LoginLockout,
    C: Clock + Clone,
{
    pub fn new(ports: RecoveryPorts<U, P, O, H, S, R, L, C>) -> Self {
        Self {
            forgot: ForgotPasswordUseCase::new(
                ports.outbox,
                ports.limiter.clone(),
                ports.clock.clone(),
            ),
            reset: ResetPasswordUseCase::new(ResetPorts {
                users: ports.users,
                resets: ports.resets,
                hasher: ports.hasher,
                sessions: ports.sessions,
                limiter: ports.limiter,
                lockout: ports.lockout,
                clock: ports.clock,
            }),
        }
    }
}

impl<U, P, O, H, S, R, L, C> RecoveryCatalog for RecoveryUseCases<U, P, O, H, S, R, L, C>
where
    U: UserRepository,
    P: PasswordResetRepository,
    O: EmailOutbox,
    H: PasswordHasher,
    S: SessionStore,
    R: RateLimiter,
    L: LoginLockout,
    C: Clock,
{
    fn forgot_password(&self, command: ForgotPasswordCommand) -> AuthFuture<'_, ()> {
        Box::pin(self.forgot.execute(command))
    }

    fn reset_password(&self, command: ResetPasswordCommand) -> AuthFuture<'_, ()> {
        Box::pin(self.reset.execute(command))
    }
}
