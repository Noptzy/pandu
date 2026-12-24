use super::{
    email_config::EmailConfig,
    env::DEFAULT_LOG_FILTER,
    env_source::{EnvSource, ProcessEnv},
    error::ConfigError,
    parse,
    reader::Reader,
    secret::Secret,
    variables::{DATABASE_URL, EMAIL_FROM, LOG_FILTER, PUBLIC_ORIGIN},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerConfig {
    pub database_url: Secret,
    pub public_origin: String,
    pub email: EmailConfig,
    pub email_from: String,
    pub log_filter: String,
}

impl WorkerConfig {
    pub fn from_process_env() -> Result<Self, ConfigError> {
        validate_worker_env(&ProcessEnv)
    }
}

pub fn validate_worker_env(source: &dyn EnvSource) -> Result<WorkerConfig, ConfigError> {
    let mut reader = Reader::new(source);
    let database_url = reader.required(DATABASE_URL, parse::database_url);
    let public_origin = reader.required(PUBLIC_ORIGIN, parse::origin);
    let email = EmailConfig::read(&mut reader);
    let email_from = reader.required(EMAIL_FROM, parse::email);
    let log_filter = reader.defaulted(LOG_FILTER, DEFAULT_LOG_FILTER.to_owned(), parse::directives);

    let (Some(database_url), Some(public_origin), Some(email), Some(email_from), Some(log_filter)) =
        (database_url, public_origin, email, email_from, log_filter)
    else {
        return Err(reader.into_error());
    };
    Ok(WorkerConfig {
        database_url,
        public_origin,
        email,
        email_from,
        log_filter,
    })
}
