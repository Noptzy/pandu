use std::process::ExitCode;

use pandu_api::{command::Command, health_probe, openapi_command, serve};

#[tokio::main]
async fn main() -> ExitCode {
    let argument = std::env::args().nth(1);
    match Command::parse(argument.as_deref()) {
        Ok(Command::Serve) => serve::run().await,
        Ok(Command::Health) => health_probe::run().await,
        Ok(Command::OpenApi) => openapi_command::run(),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
