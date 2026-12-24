use pandu_domain::business::Business;
use pandu_domain::ports::{Clock, PasswordHasher, RateLimiter, TokenGenerator};
use pandu_domain::session::SessionStore;
use pandu_domain::user::{Account, RegisterError, User, UserRepository};
use uuid::Uuid;

use crate::auth::admit::admit;
use crate::auth::commands::RegisterCommand;
use crate::auth::error::{AuthError, Conflict};
use crate::auth::hashing::hash_password;
use crate::auth::limits::REGISTER_PER_IP;
use crate::auth::open_session::open_session;
use crate::auth::registration_input::RegistrationInput;
use crate::auth::security_log;
use crate::auth::views::{CurrentUser, SignedIn};

pub struct RegisterUseCase<U, H, S, R, T, C> {
    users: U,
    hasher: H,
    sessions: S,
    limiter: R,
    tokens: T,
    clock: C,
}

impl<U, H, S, R, T, C> RegisterUseCase<U, H, S, R, T, C>
where
    U: UserRepository,
    H: PasswordHasher,
    S: SessionStore,
    R: RateLimiter,
    T: TokenGenerator,
    C: Clock,
{
    pub const fn new(users: U, hasher: H, sessions: S, limiter: R, tokens: T, clock: C) -> Self {
        Self {
            users,
            hasher,
            sessions,
            limiter,
            tokens,
            clock,
        }
    }

    pub async fn execute(&self, command: RegisterCommand) -> Result<SignedIn, AuthError> {
        admit(&self.limiter, &REGISTER_PER_IP, &command.client_ip).await?;
        let input = RegistrationInput::parse(&command)?;
        let password_hash = hash_password(&self.hasher, &input.password).await?;
        let now = self.clock.now();
        let user = User::register(Uuid::now_v7(), input.name, input.email, password_hash, now);
        let business = Business::create(Uuid::now_v7(), user.id(), input.business_name, now);
        let account = Account { user, business };
        self.users
            .register(&account)
            .await
            .map_err(|error| match error {
                RegisterError::EmailTaken => AuthError::Conflict(Conflict::EmailTaken),
                RegisterError::Storage(storage) => AuthError::Infrastructure(storage),
            })?;
        let token = match open_session(
            &self.sessions,
            &self.tokens,
            &self.clock,
            account.user.id(),
            account.business.id(),
        )
        .await
        {
            Ok(token) => token,
            Err(error) => {
                self.undo(account.user.id()).await;
                return Err(error.into());
            }
        };
        security_log::registered(account.user.id(), &command.client_ip);
        Ok(SignedIn {
            token,
            current: CurrentUser::new(&account),
        })
    }

    async fn undo(&self, user_id: Uuid) {
        if let Err(error) = self.users.remove(user_id).await {
            tracing::error!(%error, %user_id, "akun tanpa sesi belum bisa dibatalkan");
        }
    }
}
