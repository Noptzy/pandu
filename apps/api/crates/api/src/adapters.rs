use std::num::{NonZeroU32, NonZeroUsize};

use pandu_infrastructure::{
    auth::{
        Argon2Hasher, CachedSessionStore, ValkeyLoginLockout, ValkeyRateLimiter, ValkeySessionCache,
    },
    cache::{SCORE_CACHE_TTL, ValkeyImportStore, ValkeyScoreCache, valkey_link::connect_client},
    config::{AppConfig, target::connection_target},
    db::{
        connection::{DEFAULT_MAX_CONNECTIONS, connect_with},
        repository::{
            SeaOrmApprovalRepository, SeaOrmAreaRepository, SeaOrmAreaShapeRepository,
            SeaOrmBusinessRepository, SeaOrmConversationRepository, SeaOrmEmailOutbox,
            SeaOrmIdempotencyStore, SeaOrmMapPointRepository, SeaOrmMenuRepository,
            SeaOrmPasswordResetRepository, SeaOrmProductionRepository, SeaOrmSaleRepository,
            SeaOrmSessionRepository, SeaOrmUserRepository, SeaOrmWatchlistRepository,
        },
    },
    model::{GeminiClient, GeminiSettings},
    readiness::Dependencies,
};
use tracing::info;

use crate::wiring::WiringError;

#[derive(Clone)]
pub struct Adapters {
    pub approvals: SeaOrmApprovalRepository,
    pub areas: SeaOrmAreaRepository,
    pub shapes: SeaOrmAreaShapeRepository,
    pub points: SeaOrmMapPointRepository,
    pub businesses: SeaOrmBusinessRepository,
    pub conversations: SeaOrmConversationRepository,
    pub idempotency: SeaOrmIdempotencyStore,
    pub menu: SeaOrmMenuRepository,
    pub outbox: SeaOrmEmailOutbox,
    pub resets: SeaOrmPasswordResetRepository,
    pub production: SeaOrmProductionRepository,
    pub sales: SeaOrmSaleRepository,
    pub users: SeaOrmUserRepository,
    pub watchlist: SeaOrmWatchlistRepository,
    pub scores: ValkeyScoreCache,
    pub previews: ValkeyImportStore,
    pub sessions: CachedSessionStore,
    pub limiter: ValkeyRateLimiter,
    pub lockout: ValkeyLoginLockout,
    pub hasher: Argon2Hasher,
    pub model: GeminiClient,
    pub dependencies: Dependencies,
}

impl Adapters {
    pub async fn connect(config: &AppConfig) -> Result<Self, WiringError> {
        let database_target = connection_target(config.database_url.expose());
        let max_connections = config
            .database_max_connections
            .map_or(DEFAULT_MAX_CONNECTIONS, NonZeroU32::get);
        let database = connect_with(config.database_url.expose(), max_connections)
            .await
            .map_err(|_| WiringError::Database(database_target.clone()))?;
        info!(address = %database_target, "connected to postgres");

        let valkey_target = connection_target(config.valkey_url.expose());
        let valkey = connect_client(config.valkey_url.expose())
            .await
            .map_err(|_| WiringError::Valkey(valkey_target.clone()))?;
        info!(address = %valkey_target, "connected to valkey");

        let hasher = Argon2Hasher::new(config.hashing_slots.map(NonZeroUsize::get))
            .await
            .map_err(|_| WiringError::Hasher)?;
        let model = GeminiClient::new(GeminiSettings::new(
            config.gemini_api_key.clone(),
            config.gemini_models.clone(),
        ))
        .map_err(|_| WiringError::Model)?;

        Ok(Self {
            approvals: SeaOrmApprovalRepository::new(database.clone()),
            areas: SeaOrmAreaRepository::new(database.clone()),
            shapes: SeaOrmAreaShapeRepository::new(database.clone()),
            points: SeaOrmMapPointRepository::new(database.clone()),
            businesses: SeaOrmBusinessRepository::new(database.clone()),
            conversations: SeaOrmConversationRepository::new(database.clone()),
            idempotency: SeaOrmIdempotencyStore::new(database.clone()),
            menu: SeaOrmMenuRepository::new(database.clone()),
            outbox: SeaOrmEmailOutbox::new(database.clone()),
            resets: SeaOrmPasswordResetRepository::new(database.clone()),
            production: SeaOrmProductionRepository::new(database.clone()),
            sales: SeaOrmSaleRepository::new(database.clone()),
            users: SeaOrmUserRepository::new(database.clone()),
            watchlist: SeaOrmWatchlistRepository::new(database.clone()),
            scores: ValkeyScoreCache::with_client(valkey.clone(), SCORE_CACHE_TTL),
            previews: ValkeyImportStore::new(valkey.clone()),
            sessions: CachedSessionStore::new(
                SeaOrmSessionRepository::new(database.clone()),
                ValkeySessionCache::new(valkey.clone()),
            ),
            limiter: ValkeyRateLimiter::new(valkey.clone()),
            lockout: ValkeyLoginLockout::new(valkey.clone()),
            hasher,
            model,
            dependencies: Dependencies::new(database, valkey),
        })
    }
}
