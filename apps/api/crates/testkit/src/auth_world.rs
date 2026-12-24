use pandu_application::auth::{
    AuthenticateUseCase, CurrentUserUseCase, LoginCommand, LoginUseCase, LogoutUseCase,
    RegisterCommand, RegisterUseCase,
};
use pandu_domain::session::SessionToken;

use crate::fake_auth_ports::{FakeAuthPorts, fake_auth_ports};
use crate::fake_clock::FakeClock;
use crate::fake_login_lockout::FakeLoginLockout;
use crate::fake_password_hasher::FakePasswordHasher;
use crate::fake_rate_limiter::FakeRateLimiter;
use crate::fake_session_store::FakeSessionStore;
use crate::fake_token_generator::FakeTokenGenerator;
use crate::fake_user_store::FakeUserStore;
use crate::sample_accounts::{SAMPLE_PASSWORD, sample_account};

pub const EMAIL: &str = "rani@kopisenja.id";
pub const IP: &str = "203.0.113.7";

pub type Register = RegisterUseCase<
    FakeUserStore,
    FakePasswordHasher,
    FakeSessionStore,
    FakeRateLimiter,
    FakeTokenGenerator,
    FakeClock,
>;

pub type Login = LoginUseCase<
    FakeUserStore,
    FakePasswordHasher,
    FakeSessionStore,
    FakeRateLimiter,
    FakeLoginLockout,
    FakeTokenGenerator,
    FakeClock,
>;

#[must_use]
pub fn world() -> FakeAuthPorts {
    let ports = fake_auth_ports();
    FakeAuthPorts {
        users: ports
            .users
            .with_account(sample_account(EMAIL, "Kopi Senja")),
        ..ports
    }
}

#[must_use]
pub fn register(ports: &FakeAuthPorts) -> Register {
    RegisterUseCase::new(
        ports.users.clone(),
        ports.hasher.clone(),
        ports.sessions.clone(),
        ports.limiter.clone(),
        ports.tokens.clone(),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn login(ports: &FakeAuthPorts) -> Login {
    LoginUseCase::new(
        ports.users.clone(),
        ports.hasher.clone(),
        ports.sessions.clone(),
        ports.limiter.clone(),
        ports.lockout.clone(),
        ports.tokens.clone(),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn authenticate(
    ports: &FakeAuthPorts,
) -> AuthenticateUseCase<FakeUserStore, FakeSessionStore, FakeClock> {
    AuthenticateUseCase::new(
        ports.users.clone(),
        ports.sessions.clone(),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn logout(ports: &FakeAuthPorts) -> LogoutUseCase<FakeSessionStore> {
    LogoutUseCase::new(ports.sessions.clone())
}

#[must_use]
pub fn current_user(ports: &FakeAuthPorts) -> CurrentUserUseCase<FakeUserStore> {
    CurrentUserUseCase::new(ports.users.clone())
}

#[must_use]
pub fn register_command(email: &str) -> RegisterCommand {
    RegisterCommand {
        name: "Budi Santoso".to_owned(),
        email: email.to_owned(),
        password: SAMPLE_PASSWORD.to_owned(),
        business_name: "Warung Budi".to_owned(),
        client_ip: IP.to_owned(),
    }
}

#[must_use]
pub fn login_command(email: &str, password: &str) -> LoginCommand {
    LoginCommand {
        email: email.to_owned(),
        password: password.to_owned(),
        client_ip: IP.to_owned(),
        previous_sessions: Vec::new(),
    }
}

#[must_use]
pub fn rotating(email: &str, previous: SessionToken) -> LoginCommand {
    LoginCommand {
        previous_sessions: vec![previous],
        ..login_command(email, SAMPLE_PASSWORD)
    }
}
