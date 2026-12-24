use pandu_application::auth::{DeliverNextEmailUseCase, DeliveryPorts};
use pandu_infrastructure::{
    auth::{OsTokenGenerator, SystemClock},
    config::{WorkerConfig, target::connection_target},
    db::{
        connection::connect_with,
        repository::{SeaOrmEmailOutbox, SeaOrmPasswordResetRepository, SeaOrmUserRepository},
    },
    email::ConfiguredEmailSender,
};
use thiserror::Error;

const MAX_CONNECTIONS: u32 = 2;

pub type EmailDelivery = DeliverNextEmailUseCase<
    SeaOrmUserRepository,
    SeaOrmPasswordResetRepository,
    SeaOrmEmailOutbox,
    ConfiguredEmailSender,
    OsTokenGenerator,
    SystemClock,
>;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WiringError {
    #[error("cannot reach postgres at {0}")]
    Database(String),
    #[error("cannot set up the email sender from the email settings")]
    Email,
}

pub async fn email_delivery(config: &WorkerConfig) -> Result<EmailDelivery, WiringError> {
    let mailer = ConfiguredEmailSender::from_config(&config.email, &config.email_from)
        .map_err(|_| WiringError::Email)?;
    let database = connect_with(config.database_url.expose(), MAX_CONNECTIONS)
        .await
        .map_err(|_| WiringError::Database(connection_target(config.database_url.expose())))?;
    Ok(DeliverNextEmailUseCase::new(
        DeliveryPorts {
            users: SeaOrmUserRepository::new(database.clone()),
            resets: SeaOrmPasswordResetRepository::new(database.clone()),
            outbox: SeaOrmEmailOutbox::new(database),
            mailer,
            tokens: OsTokenGenerator,
            clock: SystemClock,
        },
        config.public_origin.as_str(),
    ))
}
