use pandu_application::auth::AuthPorts;

use crate::fake_clock::FakeClock;
use crate::fake_login_lockout::FakeLoginLockout;
use crate::fake_password_hasher::FakePasswordHasher;
use crate::fake_rate_limiter::FakeRateLimiter;
use crate::fake_session_store::FakeSessionStore;
use crate::fake_token_generator::FakeTokenGenerator;
use crate::fake_user_store::FakeUserStore;

pub type FakeAuthPorts = AuthPorts<
    FakeUserStore,
    FakePasswordHasher,
    FakeSessionStore,
    FakeRateLimiter,
    FakeLoginLockout,
    FakeTokenGenerator,
    FakeClock,
>;

#[must_use]
pub fn fake_auth_ports() -> FakeAuthPorts {
    AuthPorts {
        users: FakeUserStore::default(),
        hasher: FakePasswordHasher::default(),
        sessions: FakeSessionStore::default(),
        limiter: FakeRateLimiter::default(),
        lockout: FakeLoginLockout::default(),
        tokens: FakeTokenGenerator::default(),
        clock: FakeClock::default(),
    }
}
