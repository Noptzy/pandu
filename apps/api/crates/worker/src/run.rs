use std::process::ExitCode;

use pandu_infrastructure::config::WorkerConfig;
use pandu_infrastructure::observability::logger;
use pandu_infrastructure::shutdown;
use tracing::{error, info};

use crate::delivery_loop::deliver_until;
use crate::wiring::email_delivery;

pub async fn run() -> ExitCode {
    let config = match WorkerConfig::from_process_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    logger::init(&config.log_filter);
    match email_delivery(&config).await {
        Ok(delivery) => {
            info!("worker started");
            deliver_until(shutdown::signal(), async || delivery.execute().await).await;
            info!("worker stopped");
            ExitCode::SUCCESS
        }
        Err(source) => {
            error!(%source, "worker failed");
            ExitCode::FAILURE
        }
    }
}
