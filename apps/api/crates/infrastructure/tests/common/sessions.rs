use std::time::Duration;

use chrono::{DateTime, Utc};
use pandu_domain::session::{Session, SessionToken};
use pandu_domain::user::{Account, UserRepository};
use pandu_infrastructure::auth::{CachedSessionStore, ValkeySessionCache};
use pandu_infrastructure::cache::valkey_link::connect_client;
use pandu_infrastructure::db::repository::{SeaOrmSessionRepository, SeaOrmUserRepository};
use pandu_testkit::{
    FakeTokenGenerator, TestPostgres, TestValkey, sample_account, start_postgres, start_valkey,
};

pub const LIFETIME: Duration = Duration::from_mins(30);

pub struct SessionWorld {
    pub store: CachedSessionStore,
    pub sessions: SeaOrmSessionRepository,
    pub cache: ValkeySessionCache,
    pub valkey: TestValkey,
    owner: Account,
    postgres: TestPostgres,
}

impl SessionWorld {
    pub fn session(&self, started: DateTime<Utc>) -> Session {
        session_of(&self.owner, started)
    }

    pub async fn another_session(&self, started: DateTime<Utc>) -> Session {
        let account = sample_account("budi@warung.id", "Warung Budi");
        let users = SeaOrmUserRepository::new(self.postgres.connection.clone());
        users.register(&account).await.unwrap();
        session_of(&account, started)
    }
}

fn session_of(account: &Account, started: DateTime<Utc>) -> Session {
    Session::start(account.user.id(), account.business.id(), started)
}

pub fn named(name: &str) -> SessionToken {
    SessionToken::new(format!("{name:0>43}"))
}

pub fn token(number: usize) -> SessionToken {
    FakeTokenGenerator::token(number)
}

pub async fn session_world() -> SessionWorld {
    let (postgres, valkey) = tokio::join!(start_postgres(), start_valkey());
    let (postgres, valkey) = (postgres.unwrap(), valkey.unwrap());
    let owner = sample_account("rani@kopi.id", "Kopi Senja");
    let users = SeaOrmUserRepository::new(postgres.connection.clone());
    users.register(&owner).await.unwrap();
    let sessions = SeaOrmSessionRepository::new(postgres.connection.clone());
    let cache = ValkeySessionCache::new(connect_client(&valkey.url).await.unwrap());
    SessionWorld {
        store: CachedSessionStore::new(sessions.clone(), cache.clone()),
        sessions,
        cache,
        valkey,
        owner,
        postgres,
    }
}
