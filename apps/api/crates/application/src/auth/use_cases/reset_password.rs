use pandu_domain::ports::{Clock, LoginLockout, PasswordHasher, RateLimiter};
use pandu_domain::session::SessionStore;
use pandu_domain::user::{Email, Password, PasswordResetRepository, ResetToken, UserRepository};
use uuid::Uuid;

use crate::auth::admit::admit;
use crate::auth::commands::ResetPasswordCommand;
use crate::auth::error::AuthError;
use crate::auth::hashing::hash_password;
use crate::auth::limits::RESET_PER_IP;
use crate::auth::reset_ports::ResetPorts;
use crate::auth::security_log;

pub struct ResetPasswordUseCase<U, P, H, S, R, L, C> {
    ports: ResetPorts<U, P, H, S, R, L, C>,
}

impl<U, P, H, S, R, L, C> ResetPasswordUseCase<U, P, H, S, R, L, C>
where
    U: UserRepository,
    P: PasswordResetRepository,
    H: PasswordHasher,
    S: SessionStore,
    R: RateLimiter,
    L: LoginLockout,
    C: Clock,
{
    pub const fn new(ports: ResetPorts<U, P, H, S, R, L, C>) -> Self {
        Self { ports }
    }

    pub async fn execute(&self, command: ResetPasswordCommand) -> Result<(), AuthError> {
        let ports = &self.ports;
        let password = Password::parse(&command.password).map_err(AuthError::invalid_input)?;
        let token = ResetToken::parse(&command.token).ok_or(AuthError::InvalidResetToken)?;
        admit(&ports.limiter, &RESET_PER_IP, &command.client_ip).await?;
        let user_id = ports
            .resets
            .find_pending(&token, ports.clock.now())
            .await?
            .ok_or(AuthError::InvalidResetToken)?;
        let account = ports
            .users
            .find_by_id(user_id)
            .await?
            .ok_or(AuthError::InvalidResetToken)?;
        let password_hash = hash_password(&ports.hasher, &password).await?;
        ports.sessions.revoke_all(user_id).await?;
        ports
            .resets
            .redeem(&token, &password_hash, Uuid::now_v7(), ports.clock.now())
            .await?
            .ok_or(AuthError::InvalidResetToken)?;
        self.sweep(user_id, account.user.email()).await;
        security_log::password_reset(user_id, &command.client_ip);
        Ok(())
    }

    async fn sweep(&self, user_id: Uuid, email: &Email) {
        let sessions = &self.ports.sessions;
        if sessions.revoke_all(user_id).await.is_err()
            && let Err(error) = sessions.revoke_all(user_id).await
        {
            tracing::error!(%error, %user_id, "sesi lama belum bisa dicabut setelah atur ulang");
        }
        if let Err(error) = self.ports.lockout.clear(email).await {
            tracing::warn!(%error, %user_id, "penahanan masuk belum bisa dibersihkan");
        }
    }
}
