use std::time::Duration;

use chrono::Utc;
use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
use tokio::net::TcpStream;
use tokio::time::timeout;
use uuid::Uuid;

use super::mime_message::build;
use super::smtp_conversation::Conversation;
use super::smtp_data::data_payload;
use super::smtp_target::SmtpTarget;

pub const SEND_TIMEOUT: Duration = Duration::from_secs(10);
const CLIENT_NAME: &str = "localhost";
const READY: [u16; 1] = [220];
const OK: [u16; 1] = [250];
const RECIPIENT_OK: [u16; 2] = [250, 251];
const START_DATA: [u16; 1] = [354];
const GOODBYE: [u16; 1] = [221];

#[derive(Debug, Clone)]
pub struct SmtpSender {
    target: SmtpTarget,
    from: String,
    timeout: Duration,
}

impl SmtpSender {
    #[must_use]
    pub fn new(target: SmtpTarget, from: impl Into<String>) -> Self {
        Self {
            target,
            from: from.into(),
            timeout: SEND_TIMEOUT,
        }
    }

    #[must_use]
    pub fn from_url(url: &str, from: impl Into<String>) -> Option<Self> {
        SmtpTarget::parse(url).map(|target| Self::new(target, from))
    }

    #[must_use]
    pub const fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    async fn deliver(&self, message: &EmailMessage) -> Result<(), EmailError> {
        let stream = TcpStream::connect((self.target.host.as_str(), self.target.port))
            .await
            .map_err(|_| EmailError::Unreachable)?;
        let mut talk = Conversation::new(stream);
        talk.expect(&READY).await?;
        talk.command(&format!("EHLO {CLIENT_NAME}"), &OK).await?;
        talk.command(&format!("MAIL FROM:<{}>", self.from), &OK)
            .await?;
        talk.command(&format!("RCPT TO:<{}>", message.to.as_str()), &RECIPIENT_OK)
            .await?;
        talk.command("DATA", &START_DATA).await?;
        let content = build(&self.from, message, Utc::now(), Uuid::new_v4());
        talk.write(&data_payload(&content)).await?;
        talk.expect(&OK).await?;
        let _ = talk.command("QUIT", &GOODBYE).await;
        Ok(())
    }
}

impl EmailSender for SmtpSender {
    async fn send(&self, message: &EmailMessage) -> Result<(), EmailError> {
        timeout(self.timeout, self.deliver(message))
            .await
            .map_err(|_| EmailError::TimedOut)?
    }
}
