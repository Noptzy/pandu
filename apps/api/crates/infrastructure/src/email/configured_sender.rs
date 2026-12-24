use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
use thiserror::Error;

use super::http_sender::{HttpSender, SEND_TIMEOUT};
use super::smtp_sender::SmtpSender;
use crate::config::EmailConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("pengaturan pengiriman email tidak bisa dipakai")]
pub struct EmailSetupError;

#[derive(Clone)]
pub enum ConfiguredEmailSender {
    Smtp(SmtpSender),
    Http(HttpSender),
}

impl ConfiguredEmailSender {
    pub fn from_config(config: &EmailConfig, from: &str) -> Result<Self, EmailSetupError> {
        tracing::info!(transport = transport_of(config), "pengiriman email siap");
        match config {
            EmailConfig::Smtp { url } => SmtpSender::from_url(url.expose(), from)
                .map(Self::Smtp)
                .ok_or(EmailSetupError),
            EmailConfig::Http { api_url, api_key } => {
                HttpSender::new(api_url, api_key, from, SEND_TIMEOUT)
                    .map(Self::Http)
                    .map_err(|_| EmailSetupError)
            }
        }
    }
}

const fn transport_of(config: &EmailConfig) -> &'static str {
    match config {
        EmailConfig::Smtp { .. } => "smtp",
        EmailConfig::Http { .. } => "http",
    }
}

impl EmailSender for ConfiguredEmailSender {
    async fn send(&self, message: &EmailMessage) -> Result<(), EmailError> {
        match self {
            Self::Smtp(sender) => sender.send(message).await,
            Self::Http(sender) => sender.send(message).await,
        }
    }
}
