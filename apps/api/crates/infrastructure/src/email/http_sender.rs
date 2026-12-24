use std::error::Error;
use std::time::Duration;

use pandu_domain::ports::{EmailError, EmailMessage, EmailSender};
use reqwest::{Client, redirect::Policy};
use serde::Serialize;

use crate::config::Secret;

pub const SEND_TIMEOUT: Duration = Duration::from_secs(10);
const SENDER_NAME: &str = "PANDU";
const USER_AGENT: &str = concat!("pandu-api/", env!("CARGO_PKG_VERSION"));

#[derive(Clone)]
pub struct HttpSender {
    client: Client,
    api_url: String,
    api_key: String,
    from: String,
}

#[derive(Serialize)]
struct Payload<'a> {
    from: &'a str,
    to: [&'a str; 1],
    subject: &'a str,
    html: &'a str,
    text: &'a str,
}

impl HttpSender {
    pub fn new(
        api_url: &Secret,
        api_key: &Secret,
        from: &str,
        timeout: Duration,
    ) -> Result<Self, EmailError> {
        let client = Client::builder()
            .timeout(timeout)
            .redirect(Policy::none())
            .user_agent(USER_AGENT)
            .build()
            .map_err(|_| EmailError::Unreachable)?;
        Ok(Self {
            client,
            api_url: api_url.expose().to_owned(),
            api_key: api_key.expose().to_owned(),
            from: format!("{SENDER_NAME} <{from}>"),
        })
    }
}

fn causes(error: &(dyn Error + 'static)) -> String {
    std::iter::successors(Some(error), |current| Error::source(*current))
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(": ")
}

fn failure(error: &reqwest::Error) -> EmailError {
    tracing::warn!(cause = %causes(error), "layanan email tidak bisa dijangkau");
    if error.is_timeout() {
        EmailError::TimedOut
    } else {
        EmailError::Unreachable
    }
}

impl EmailSender for HttpSender {
    async fn send(&self, message: &EmailMessage) -> Result<(), EmailError> {
        let payload = Payload {
            from: &self.from,
            to: [message.to.as_str()],
            subject: &message.subject,
            html: &message.html,
            text: &message.text,
        };
        let response = self
            .client
            .post(&self.api_url)
            .bearer_auth(&self.api_key)
            .json(&payload)
            .send()
            .await
            .map_err(|error| failure(&error.without_url()))?;
        let status = response.status();
        if status.is_success() {
            return Ok(());
        }
        tracing::warn!(status = status.as_u16(), "layanan email menolak pengiriman");
        Err(EmailError::Rejected)
    }
}
