use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    process::ExitCode,
    time::Duration,
};

use pandu_infrastructure::config::{AppConfig, ConfigError};
use reqwest::{Client, StatusCode, redirect::Policy};
use thiserror::Error;

pub const PROBE_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Error)]
pub enum ProbeError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("health request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("health endpoint answered {0}")]
    Unhealthy(StatusCode),
}

pub async fn run() -> ExitCode {
    match probe_configured_addr().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[must_use]
pub fn probe_url(addr: SocketAddr) -> String {
    let host = match addr.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        ip => ip,
    };
    format!("http://{}/api/health", SocketAddr::new(host, addr.port()))
}

pub async fn probe(url: &str, timeout: Duration) -> Result<(), ProbeError> {
    let response = Client::builder()
        .timeout(timeout)
        .redirect(Policy::none())
        .no_proxy()
        .build()?
        .get(url)
        .send()
        .await?;
    match response.status() {
        StatusCode::OK => Ok(()),
        other => Err(ProbeError::Unhealthy(other)),
    }
}

async fn probe_configured_addr() -> Result<(), ProbeError> {
    let config = AppConfig::from_process_env()?;
    let url = probe_url(config.api_addr);
    probe(&url, PROBE_TIMEOUT).await
}
