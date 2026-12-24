use pandu_domain::ports::{Admission, Clock, EmailOutbox, EmailRequest, RateLimiter};
use pandu_domain::user::Email;
use uuid::Uuid;

use crate::auth::admit::admit;
use crate::auth::commands::ForgotPasswordCommand;
use crate::auth::error::AuthError;
use crate::auth::limits::{FORGOT_PER_EMAIL, FORGOT_PER_IP};
use crate::auth::security_log;

pub struct ForgotPasswordUseCase<O, R, C> {
    outbox: O,
    limiter: R,
    clock: C,
}

impl<O: EmailOutbox, R: RateLimiter, C: Clock> ForgotPasswordUseCase<O, R, C> {
    pub const fn new(outbox: O, limiter: R, clock: C) -> Self {
        Self {
            outbox,
            limiter,
            clock,
        }
    }

    pub async fn execute(&self, command: ForgotPasswordCommand) -> Result<(), AuthError> {
        let email = Email::parse(&command.email).map_err(AuthError::invalid_input)?;
        admit(&self.limiter, &FORGOT_PER_IP, &command.client_ip).await?;
        let admission = self
            .limiter
            .hit(&FORGOT_PER_EMAIL, email.normalized())
            .await?;
        if matches!(admission, Admission::Blocked { .. }) {
            security_log::rate_limited(FORGOT_PER_EMAIL.bucket);
            return Ok(());
        }
        self.outbox
            .enqueue(
                Uuid::now_v7(),
                &EmailRequest::ResetLink { email },
                self.clock.now(),
            )
            .await?;
        Ok(())
    }
}
