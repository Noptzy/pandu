use pandu_domain::ports::{
    Clock, LockScope, LoginLockout, PasswordHasher, RateLimiter, TokenGenerator,
};
use pandu_domain::session::SessionStore;
use pandu_domain::user::{Account, Email, Password, PasswordError, UserRepository};

use crate::auth::admit::admit;
use crate::auth::commands::LoginCommand;
use crate::auth::error::{AuthError, InvalidInput};
use crate::auth::hashing::verify_password;
use crate::auth::limits::{
    ACCOUNT_LOCK, ACCOUNT_LOCKOUT_THRESHOLD, FAILURE_MEMORY, LOGIN_PER_EMAIL, LOGIN_PER_IP,
    lock_duration,
};
use crate::auth::open_session::open_session;
use crate::auth::security_log;
use crate::auth::views::{CurrentUser, SignedIn};

pub struct LoginUseCase<U, H, S, R, L, T, C> {
    users: U,
    hasher: H,
    sessions: S,
    limiter: R,
    lockout: L,
    tokens: T,
    clock: C,
}

fn parse_password(raw: &str) -> Result<Option<Password>, InvalidInput> {
    match Password::parse(raw) {
        Ok(password) => Ok(Some(password)),
        Err(PasswordError::TooShort) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

impl<U, H, S, R, L, T, C> LoginUseCase<U, H, S, R, L, T, C>
where
    U: UserRepository,
    H: PasswordHasher,
    S: SessionStore,
    R: RateLimiter,
    L: LoginLockout,
    T: TokenGenerator,
    C: Clock,
{
    pub const fn new(
        users: U,
        hasher: H,
        sessions: S,
        limiter: R,
        lockout: L,
        tokens: T,
        clock: C,
    ) -> Self {
        Self {
            users,
            hasher,
            sessions,
            limiter,
            lockout,
            tokens,
            clock,
        }
    }

    pub async fn execute(&self, command: LoginCommand) -> Result<SignedIn, AuthError> {
        let email = Email::parse(&command.email).map_err(InvalidInput::from);
        let password = parse_password(&command.password);
        let (email, password) = match (email, password) {
            (Ok(email), Ok(password)) => (email, password),
            (email, password) => {
                return Err(AuthError::InvalidInput(
                    [email.err(), password.err()]
                        .into_iter()
                        .flatten()
                        .collect(),
                ));
            }
        };
        let client = command.client_ip.as_str();
        admit(&self.limiter, &LOGIN_PER_IP, client).await?;
        if let Some(retry_after) = self.lockout.remaining(&email, client).await? {
            security_log::login_refused_while_locked(client);
            return Err(AuthError::RateLimited { retry_after });
        }
        admit(&self.limiter, &LOGIN_PER_EMAIL, email.normalized()).await?;
        let account = self.users.find_by_email(&email).await?;
        let matches = match &password {
            Some(password) => {
                let stored = account.as_ref().map(|found| found.user.password_hash());
                verify_password(&self.hasher, password, stored).await?
            }
            None => false,
        };
        let user_id = account.as_ref().map(|found| found.user.id());
        let Some(account) = account.filter(|_| matches) else {
            security_log::login_failed(client, user_id);
            return Err(self.fail(&email, client).await);
        };
        self.lockout.forgive(&email, client).await?;
        for previous in &command.previous_sessions {
            self.sessions.revoke(previous).await?;
        }
        self.sign_in(account).await
    }

    async fn sign_in(&self, account: Account) -> Result<SignedIn, AuthError> {
        let token = open_session(
            &self.sessions,
            &self.tokens,
            &self.clock,
            account.user.id(),
            account.business.id(),
        )
        .await?;
        let latest = self.users.find_by_id(account.user.id()).await?;
        if latest.is_none_or(|found| found.user.password_hash() != account.user.password_hash()) {
            self.sessions.revoke(&token).await?;
            return Err(AuthError::InvalidCredentials);
        }
        Ok(SignedIn {
            token,
            current: CurrentUser::new(&account),
        })
    }

    async fn fail(&self, email: &Email, client: &str) -> AuthError {
        match self.record_failure(email, client).await {
            Ok(()) => AuthError::InvalidCredentials,
            Err(error) => error,
        }
    }

    async fn record_failure(&self, email: &Email, client: &str) -> Result<(), AuthError> {
        let counts = self
            .lockout
            .record_failure(email, client, FAILURE_MEMORY)
            .await?;
        if let Some(duration) = lock_duration(counts.client) {
            security_log::login_locked(client, "client", duration);
            self.lockout
                .lock(email, LockScope::Client(client), duration)
                .await?;
        }
        if counts.account >= ACCOUNT_LOCKOUT_THRESHOLD {
            security_log::login_locked(client, "account", ACCOUNT_LOCK);
            self.lockout
                .lock(email, LockScope::Account, ACCOUNT_LOCK)
                .await?;
        }
        Ok(())
    }
}
