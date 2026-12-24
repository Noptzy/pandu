use std::{future::Future, io, net::SocketAddr, process::ExitCode};

use pandu_infrastructure::config::AppConfig;
use pandu_infrastructure::observability::logger;
use pandu_infrastructure::shutdown;
use pandu_presentation::{AppState, build_router};
use thiserror::Error;
use tokio::net::TcpListener;
use tracing::{error, info};

use crate::wiring::{WiringError, build_state};

#[derive(Debug, Error)]
pub enum ServeError {
    #[error("cannot bind the listen address: {0}")]
    Bind(#[source] io::Error),
    #[error("server stopped with an error: {0}")]
    Serve(#[source] io::Error),
    #[error(transparent)]
    Wiring(#[from] WiringError),
}

pub async fn run() -> ExitCode {
    let config = match AppConfig::from_process_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    logger::init(&config.log_filter);
    match listen_and_serve(&config).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(source) => {
            error!(%source, "api failed");
            ExitCode::FAILURE
        }
    }
}

pub async fn serve(
    listener: TcpListener,
    state: AppState,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<(), ServeError> {
    axum::serve(
        listener,
        build_router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown)
    .await
    .map_err(ServeError::Serve)
}

async fn listen_and_serve(config: &AppConfig) -> Result<(), ServeError> {
    let listener = TcpListener::bind(config.api_addr)
        .await
        .map_err(ServeError::Bind)?;
    let state = build_state(config).await?;
    info!(addr = %config.api_addr, expose_docs = config.expose_docs, "api listening");
    serve(listener, state, shutdown::signal()).await?;
    info!("api stopped");
    Ok(())
}
