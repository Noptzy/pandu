use std::path::PathBuf;
use std::sync::Arc;

use axum_test::TestServer;
use pandu_application::UseCases;
use pandu_application::area::{AreaUseCases, MapUseCases};
use pandu_application::auth::{AuthPorts, AuthUseCases, RecoveryPorts, RecoveryUseCases};
use pandu_application::business::BusinessUseCases;
use pandu_application::idempotency::IdempotencyUseCases;
use pandu_bootstrap::{loaders::run_all, seed_files::read_seed};
use pandu_infrastructure::{
    auth::{
        Argon2Hasher, CachedSessionStore, OsTokenGenerator, SystemClock, ValkeyLoginLockout,
        ValkeyRateLimiter, ValkeySessionCache,
    },
    cache::{SCORE_CACHE_TTL, ValkeyScoreCache, valkey_link::connect_client},
    db::{
        connection::connect,
        repository::{
            SeaOrmAreaRepository, SeaOrmAreaShapeRepository, SeaOrmBusinessRepository,
            SeaOrmEmailOutbox, SeaOrmIdempotencyStore, SeaOrmMapPointRepository,
            SeaOrmPasswordResetRepository, SeaOrmSessionRepository, SeaOrmUserRepository,
        },
    },
};
use pandu_presentation::build_router;
use pandu_testkit::{FakeServices, TestPostgres, TestValkey, start_postgres, start_valkey};
use sea_orm::DatabaseConnection;

pub struct RealStack {
    pub server: TestServer,
    pub database: DatabaseConnection,
    pub valkey: TestValkey,
    pub _postgres: TestPostgres,
}

pub async fn real_stack() -> RealStack {
    let postgres = start_postgres().await.expect("postgres container starts");
    let valkey = start_valkey().await.expect("valkey container starts");
    let seed_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../bootstrap/seed");
    let seed = read_seed(&seed_dir).await.expect("real seed loads");
    run_all(&postgres.connection, &seed)
        .await
        .expect("seed loads into the database");
    let database = connect(&postgres.url).await.expect("app connects");
    let client = connect_client(&valkey.url).await.expect("valkey connects");
    let hasher = Argon2Hasher::new(Some(2)).await.expect("hasher starts");
    let users = SeaOrmUserRepository::new(database.clone());
    let sessions = CachedSessionStore::new(
        SeaOrmSessionRepository::new(database.clone()),
        ValkeySessionCache::new(client.clone()),
    );
    let limiter = ValkeyRateLimiter::new(client.clone());
    let lockout = ValkeyLoginLockout::new(client.clone());
    let auth = AuthUseCases::new(AuthPorts {
        users: users.clone(),
        hasher: hasher.clone(),
        sessions: sessions.clone(),
        limiter: limiter.clone(),
        lockout: lockout.clone(),
        tokens: OsTokenGenerator,
        clock: SystemClock,
    });
    let resets = SeaOrmPasswordResetRepository::new(database.clone());
    let outbox = SeaOrmEmailOutbox::new(database.clone());
    let recovery = RecoveryUseCases::new(RecoveryPorts {
        users,
        resets,
        outbox,
        hasher,
        sessions: sessions.clone(),
        limiter,
        lockout,
        clock: SystemClock,
    });
    let business = BusinessUseCases::new(
        SeaOrmBusinessRepository::new(database.clone()),
        SystemClock,
        sessions,
    );
    let services = FakeServices {
        expose_docs: true,
        ..FakeServices::default()
    };
    let state = services.state_of(UseCases {
        areas: Arc::new(AreaUseCases::new(
            SeaOrmAreaRepository::new(database.clone()),
            ValkeyScoreCache::with_client(client, SCORE_CACHE_TTL),
        )),
        map: Arc::new(MapUseCases::new(
            SeaOrmMapPointRepository::new(database.clone()),
            SeaOrmAreaShapeRepository::new(database.clone()),
        )),
        auth: Arc::new(auth),
        recovery: Arc::new(recovery),
        business: Arc::new(business),
        idempotency: Arc::new(IdempotencyUseCases::new(
            SeaOrmIdempotencyStore::new(database.clone()),
            SystemClock,
        )),
        ..services.use_cases()
    });
    RealStack {
        server: TestServer::new(build_router(state)),
        database,
        valkey,
        _postgres: postgres,
    }
}
