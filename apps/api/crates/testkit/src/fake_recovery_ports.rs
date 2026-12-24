use pandu_application::auth::{DeliverNextEmailUseCase, Delivery, DeliveryPorts, RecoveryPorts};
use pandu_domain::ports::EmailMessage;

use crate::fake_auth_ports::FakeAuthPorts;
use crate::fake_clock::FakeClock;
use crate::fake_email_outbox::FakeEmailOutbox;
use crate::fake_email_sender::FakeEmailSender;
use crate::fake_login_lockout::FakeLoginLockout;
use crate::fake_password_hasher::FakePasswordHasher;
use crate::fake_password_reset_store::FakePasswordResetStore;
use crate::fake_rate_limiter::FakeRateLimiter;
use crate::fake_session_store::FakeSessionStore;
use crate::fake_token_generator::FakeTokenGenerator;
use crate::fake_user_store::FakeUserStore;

pub const PUBLIC_ORIGIN: &str = "https://pandu.example";

pub type FakeDelivery = DeliverNextEmailUseCase<
    FakeUserStore,
    FakePasswordResetStore,
    FakeEmailOutbox,
    FakeEmailSender,
    FakeTokenGenerator,
    FakeClock,
>;

pub type FakeRecoveryUseCasePorts = RecoveryPorts<
    FakeUserStore,
    FakePasswordResetStore,
    FakeEmailOutbox,
    FakePasswordHasher,
    FakeSessionStore,
    FakeRateLimiter,
    FakeLoginLockout,
    FakeClock,
>;

#[derive(Clone)]
pub struct FakeRecoveryPorts {
    pub users: FakeUserStore,
    pub resets: FakePasswordResetStore,
    pub outbox: FakeEmailOutbox,
    pub mailer: FakeEmailSender,
    pub hasher: FakePasswordHasher,
    pub sessions: FakeSessionStore,
    pub limiter: FakeRateLimiter,
    pub lockout: FakeLoginLockout,
    pub tokens: FakeTokenGenerator,
    pub clock: FakeClock,
}

impl FakeRecoveryPorts {
    #[must_use]
    pub fn use_case_ports(&self) -> FakeRecoveryUseCasePorts {
        RecoveryPorts {
            users: self.users.clone(),
            resets: self.resets.clone(),
            outbox: self.outbox.clone(),
            hasher: self.hasher.clone(),
            sessions: self.sessions.clone(),
            limiter: self.limiter.clone(),
            lockout: self.lockout.clone(),
            clock: self.clock.clone(),
        }
    }

    #[must_use]
    pub fn delivery(&self) -> FakeDelivery {
        DeliverNextEmailUseCase::new(
            DeliveryPorts {
                users: self.users.clone(),
                resets: self.resets.clone(),
                outbox: self.outbox.clone(),
                mailer: self.mailer.clone(),
                tokens: self.tokens.clone(),
                clock: self.clock.clone(),
            },
            PUBLIC_ORIGIN,
        )
    }

    pub async fn deliver_pending(&self) -> Vec<EmailMessage> {
        let delivery = self.delivery();
        while delivery.execute().await.expect("the outbox answers") != Delivery::Idle {}
        self.mailer.sent()
    }
}

#[must_use]
pub fn fake_recovery_ports(auth: &FakeAuthPorts) -> FakeRecoveryPorts {
    let outbox = FakeEmailOutbox::default();
    FakeRecoveryPorts {
        users: auth.users.clone(),
        resets: FakePasswordResetStore::new(auth.users.clone(), outbox.clone()),
        outbox,
        mailer: FakeEmailSender::default(),
        hasher: auth.hasher.clone(),
        sessions: auth.sessions.clone(),
        limiter: auth.limiter.clone(),
        lockout: auth.lockout.clone(),
        tokens: auth.tokens.clone(),
        clock: auth.clock.clone(),
    }
}
