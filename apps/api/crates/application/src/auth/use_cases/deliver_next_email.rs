use chrono::{DateTime, TimeDelta, Utc};
use pandu_domain::StorageError;
use pandu_domain::ports::{
    Clock, EmailOutbox, EmailRequest, EmailSender, QueuedEmail, TokenGenerator,
};
use pandu_domain::user::{Email, PasswordResetRepository, UserRepository};
use uuid::Uuid;

use crate::auth::delivery_error::DeliveryError;
use crate::auth::delivery_ports::DeliveryPorts;
use crate::auth::limits::RESET_TOKEN_LIFETIME;
use crate::auth::mail::{password_changed_message, reset_link_message};
use crate::auth::web_paths::{FORGOT_PAGE_PATH, RESET_PAGE_PATH};

pub const DELIVERY_LEASE: TimeDelta = TimeDelta::minutes(2);
pub const DELIVERY_ATTEMPTS: u32 = 6;
pub const FIRST_RETRY_DELAY: TimeDelta = TimeDelta::seconds(30);
const JITTER_DIVISOR: i64 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Idle,
    Finished,
    Postponed,
    Dropped,
}

pub struct DeliverNextEmailUseCase<U, P, O, M, T, C> {
    ports: DeliveryPorts<U, P, O, M, T, C>,
    public_origin: String,
}

impl<U, P, O, M, T, C> DeliverNextEmailUseCase<U, P, O, M, T, C>
where
    U: UserRepository,
    P: PasswordResetRepository,
    O: EmailOutbox,
    M: EmailSender,
    T: TokenGenerator,
    C: Clock,
{
    pub fn new(ports: DeliveryPorts<U, P, O, M, T, C>, public_origin: impl Into<String>) -> Self {
        Self {
            ports,
            public_origin: public_origin.into(),
        }
    }

    pub async fn execute(&self) -> Result<Delivery, StorageError> {
        let now = self.ports.clock.now();
        let Some(queued) = self.ports.outbox.claim(now, now + DELIVERY_LEASE).await? else {
            return Ok(Delivery::Idle);
        };
        match self.deliver(&queued.request, now).await {
            Ok(()) => {
                self.ports.outbox.remove(queued.id).await?;
                Ok(Delivery::Finished)
            }
            Err(error) => self.put_off(&queued, &error).await,
        }
    }

    async fn put_off(
        &self,
        queued: &QueuedEmail,
        error: &DeliveryError,
    ) -> Result<Delivery, StorageError> {
        let (id, attempts) = (queued.id, queued.attempts);
        if attempts >= DELIVERY_ATTEMPTS {
            tracing::error!(%error, %id, attempts, "email dibuang setelah terus gagal");
            self.ports.outbox.remove(id).await?;
            return Ok(Delivery::Dropped);
        }
        tracing::warn!(%error, %id, attempts, "email belum terkirim dan akan dicoba lagi");
        let available_at = self.ports.clock.now() + retry_delay(attempts, id);
        self.ports.outbox.postpone(id, available_at).await?;
        Ok(Delivery::Postponed)
    }

    async fn deliver(
        &self,
        request: &EmailRequest,
        now: DateTime<Utc>,
    ) -> Result<(), DeliveryError> {
        match request {
            EmailRequest::ResetLink { email } => self.send_reset_link(email, now).await,
            EmailRequest::PasswordChanged { user_id } => self.send_changed_notice(*user_id).await,
        }
    }

    async fn send_reset_link(
        &self,
        email: &Email,
        now: DateTime<Utc>,
    ) -> Result<(), DeliveryError> {
        let Some(account) = self.ports.users.find_by_email(email).await? else {
            return Ok(());
        };
        let token = self.ports.tokens.reset_token();
        self.ports
            .resets
            .issue(account.user.id(), &token, now, now + RESET_TOKEN_LIFETIME)
            .await?;
        let link = format!(
            "{}{RESET_PAGE_PATH}#token={}",
            self.public_origin,
            token.expose()
        );
        let message = reset_link_message(account.user.email(), &link);
        self.ports.mailer.send(&message).await?;
        Ok(())
    }

    async fn send_changed_notice(&self, user_id: Uuid) -> Result<(), DeliveryError> {
        let Some(account) = self.ports.users.find_by_id(user_id).await? else {
            return Ok(());
        };
        let forgot_link = format!("{}{FORGOT_PAGE_PATH}", self.public_origin);
        let message = password_changed_message(account.user.email(), &forgot_link);
        self.ports.mailer.send(&message).await?;
        Ok(())
    }
}

#[must_use]
pub fn retry_delay(attempts: u32, id: Uuid) -> TimeDelta {
    let doublings = attempts.clamp(1, DELIVERY_ATTEMPTS) - 1;
    let base = FIRST_RETRY_DELAY * 2_i32.pow(doublings);
    let spread = base.num_milliseconds() / JITTER_DIVISOR;
    let random_tail = i64::from(id.as_bytes()[15]);
    base + TimeDelta::milliseconds(spread * random_tail / i64::from(u8::MAX))
}
