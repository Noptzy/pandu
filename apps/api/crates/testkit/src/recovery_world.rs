use pandu_application::auth::{
    ForgotPasswordCommand, ForgotPasswordUseCase, ResetPasswordCommand, ResetPasswordUseCase,
    ResetPorts,
};
use pandu_domain::ports::EmailMessage;
use pandu_domain::user::ResetToken;

use crate::auth_world;
use crate::fake_auth_ports::FakeAuthPorts;
use crate::fake_clock::FakeClock;
use crate::fake_email_outbox::FakeEmailOutbox;
use crate::fake_login_lockout::FakeLoginLockout;
use crate::fake_password_hasher::FakePasswordHasher;
use crate::fake_password_reset_store::FakePasswordResetStore;
use crate::fake_rate_limiter::FakeRateLimiter;
use crate::fake_recovery_ports::{FakeRecoveryPorts, fake_recovery_ports};
use crate::fake_session_store::FakeSessionStore;
use crate::fake_user_store::FakeUserStore;

pub use crate::fake_recovery_ports::PUBLIC_ORIGIN as ORIGIN;

pub const NEW_PASSWORD: &str = "kata-sandi-yang-baru";

pub type Forgot = ForgotPasswordUseCase<FakeEmailOutbox, FakeRateLimiter, FakeClock>;

pub type Reset = ResetPasswordUseCase<
    FakeUserStore,
    FakePasswordResetStore,
    FakePasswordHasher,
    FakeSessionStore,
    FakeRateLimiter,
    FakeLoginLockout,
    FakeClock,
>;

#[must_use]
pub fn world() -> (FakeAuthPorts, FakeRecoveryPorts) {
    let auth = auth_world::world();
    let recovery = fake_recovery_ports(&auth);
    (auth, recovery)
}

#[must_use]
pub fn forgot(ports: &FakeRecoveryPorts) -> Forgot {
    ForgotPasswordUseCase::new(
        ports.outbox.clone(),
        ports.limiter.clone(),
        ports.clock.clone(),
    )
}

#[must_use]
pub fn reset(ports: &FakeRecoveryPorts) -> Reset {
    ResetPasswordUseCase::new(ResetPorts {
        users: ports.users.clone(),
        resets: ports.resets.clone(),
        hasher: ports.hasher.clone(),
        sessions: ports.sessions.clone(),
        limiter: ports.limiter.clone(),
        lockout: ports.lockout.clone(),
        clock: ports.clock.clone(),
    })
}

#[must_use]
pub fn forgot_command(email: &str) -> ForgotPasswordCommand {
    ForgotPasswordCommand {
        email: email.to_owned(),
        client_ip: auth_world::IP.to_owned(),
    }
}

#[must_use]
pub fn reset_command(token: &str, password: &str) -> ResetPasswordCommand {
    ResetPasswordCommand {
        token: token.to_owned(),
        password: password.to_owned(),
        client_ip: auth_world::IP.to_owned(),
    }
}

#[must_use]
pub fn token_in(message: &EmailMessage) -> ResetToken {
    let raw = message
        .text
        .split("token=")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .expect("a reset link in the email");
    ResetToken::parse(raw).expect("a well formed reset token")
}

pub async fn request_token(ports: &FakeRecoveryPorts, email: &str) -> ResetToken {
    forgot(ports)
        .execute(forgot_command(email))
        .await
        .expect("the request is accepted");
    let message = ports
        .deliver_pending()
        .await
        .pop()
        .expect("a reset email was sent");
    token_in(&message)
}
