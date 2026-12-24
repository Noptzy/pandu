use super::{
    env::{AppConfig, DEFAULT_API_ADDR, DEFAULT_GEMINI_MODELS, DEFAULT_LOG_FILTER},
    env_source::EnvSource,
    error::ConfigError,
    parse,
    reader::Reader,
    variables::{
        API_ADDR, COOKIE_SECURE, DATABASE_MAX_CONNECTIONS, DATABASE_URL, EXPOSE_DOCS,
        GEMINI_API_KEY, GEMINI_MODELS, HASHING_SLOTS, LOG_FILTER, PUBLIC_ORIGIN, VALKEY_URL,
    },
};

pub fn validate_env(source: &dyn EnvSource) -> Result<AppConfig, ConfigError> {
    let mut reader = Reader::new(source);
    let api_addr = reader.defaulted(API_ADDR, DEFAULT_API_ADDR, parse::addr);
    let database_url = reader.required(DATABASE_URL, parse::database_url);
    let database_max_connections = reader.optional(DATABASE_MAX_CONNECTIONS, parse::connections);
    let valkey_url = reader.required(VALKEY_URL, parse::valkey_url);
    let public_origin = reader.required(PUBLIC_ORIGIN, parse::origin);
    let expose_docs = reader.defaulted(EXPOSE_DOCS, false, parse::flag);
    let cookie_secure = reader.defaulted(COOKIE_SECURE, true, parse::flag);
    let hashing_slots = reader.optional(HASHING_SLOTS, parse::slots);
    let gemini_field = reader.read(GEMINI_API_KEY);
    let gemini_models = reader.blankable(GEMINI_MODELS, parse::models);
    let log_filter = reader.defaulted(LOG_FILTER, DEFAULT_LOG_FILTER.to_owned(), parse::directives);

    let (
        Some(api_addr),
        Some(database_url),
        Some(database_max_connections),
        Some(valkey_url),
        Some(public_origin),
        Some(expose_docs),
        Some(cookie_secure),
        Some(hashing_slots),
        Some(gemini_field),
        Some(gemini_models),
        Some(log_filter),
    ) = (
        api_addr,
        database_url,
        database_max_connections,
        valkey_url,
        public_origin,
        expose_docs,
        cookie_secure,
        hashing_slots,
        gemini_field,
        gemini_models,
        log_filter,
    )
    else {
        return Err(reader.into_error());
    };
    Ok(AppConfig {
        api_addr,
        database_url,
        database_max_connections,
        valkey_url,
        public_origin,
        expose_docs,
        cookie_secure,
        hashing_slots,
        gemini_api_key: gemini_field.into_secret(),
        gemini_models: gemini_models
            .unwrap_or_else(|| DEFAULT_GEMINI_MODELS.map(str::to_owned).to_vec()),
        log_filter,
    })
}
