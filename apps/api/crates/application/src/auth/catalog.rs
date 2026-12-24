use pandu_domain::ports::{Clock, LoginLockout, PasswordHasher, RateLimiter, TokenGenerator};
use pandu_domain::session::{SessionStore, SessionToken};
use pandu_domain::user::UserRepository;

use crate::ServiceFuture;
use crate::auth::{
    AuthError, AuthPorts, AuthenticateUseCase, AuthenticatedOwner, CurrentUser, CurrentUserUseCase,
    LoginCommand, LoginUseCase, LogoutUseCase, RegisterCommand, RegisterUseCase, SignedIn,
};

pub type AuthFuture<'a, T> = ServiceFuture<'a, T, AuthError>;

pub trait AuthCatalog: Send + Sync {
    fn register(&self, command: RegisterCommand) -> AuthFuture<'_, SignedIn>;

    fn login(&self, command: LoginCommand) -> AuthFuture<'_, SignedIn>;

    fn logout<'a>(&'a self, token: Option<&'a SessionToken>) -> AuthFuture<'a, ()>;

    fn authenticate<'a>(&'a self, token: &'a SessionToken) -> AuthFuture<'a, AuthenticatedOwner>;

    fn peek<'a>(&'a self, token: &'a SessionToken) -> AuthFuture<'a, AuthenticatedOwner>;

    fn current_user<'a>(&'a self, owner: &'a AuthenticatedOwner) -> AuthFuture<'a, CurrentUser>;
}

pub struct AuthUseCases<U, H, S, R, L, T, C> {
    register: RegisterUseCase<U, H, S, R, T, C>,
    login: LoginUseCase<U, H, S, R, L, T, C>,
    logout: LogoutUseCase<S>,
    authenticate: AuthenticateUseCase<U, S, C>,
    current_user: CurrentUserUseCase<U>,
}

impl<U, H, S, R, L, T, C> AuthUseCases<U, H, S, R, L, T, C>
where
    U: UserRepository + Clone,
    H: PasswordHasher + Clone,
    S: SessionStore + Clone,
    R: RateLimiter + Clone,
    L: LoginLockout + Clone,
    T: TokenGenerator + Clone,
    C: Clock + Clone,
{
    pub fn new(ports: AuthPorts<U, H, S, R, L, T, C>) -> Self {
        Self {
            register: RegisterUseCase::new(
                ports.users.clone(),
                ports.hasher.clone(),
                ports.sessions.clone(),
                ports.limiter.clone(),
                ports.tokens.clone(),
                ports.clock.clone(),
            ),
            login: LoginUseCase::new(
                ports.users.clone(),
                ports.hasher,
                ports.sessions.clone(),
                ports.limiter,
                ports.lockout,
                ports.tokens,
                ports.clock.clone(),
            ),
            logout: LogoutUseCase::new(ports.sessions.clone()),
            authenticate: AuthenticateUseCase::new(
                ports.users.clone(),
                ports.sessions,
                ports.clock,
            ),
            current_user: CurrentUserUseCase::new(ports.users),
        }
    }
}

impl<U, H, S, R, L, T, C> AuthCatalog for AuthUseCases<U, H, S, R, L, T, C>
where
    U: UserRepository,
    H: PasswordHasher,
    S: SessionStore,
    R: RateLimiter,
    L: LoginLockout,
    T: TokenGenerator,
    C: Clock,
{
    fn register(&self, command: RegisterCommand) -> AuthFuture<'_, SignedIn> {
        Box::pin(self.register.execute(command))
    }

    fn login(&self, command: LoginCommand) -> AuthFuture<'_, SignedIn> {
        Box::pin(self.login.execute(command))
    }

    fn logout<'a>(&'a self, token: Option<&'a SessionToken>) -> AuthFuture<'a, ()> {
        Box::pin(self.logout.execute(token))
    }

    fn authenticate<'a>(&'a self, token: &'a SessionToken) -> AuthFuture<'a, AuthenticatedOwner> {
        Box::pin(self.authenticate.execute(token))
    }

    fn peek<'a>(&'a self, token: &'a SessionToken) -> AuthFuture<'a, AuthenticatedOwner> {
        Box::pin(self.authenticate.peek(token))
    }

    fn current_user<'a>(&'a self, owner: &'a AuthenticatedOwner) -> AuthFuture<'a, CurrentUser> {
        Box::pin(self.current_user.execute(owner))
    }
}
