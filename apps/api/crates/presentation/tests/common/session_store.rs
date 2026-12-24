use pandu_infrastructure::auth::{CachedSessionStore, ValkeySessionCache};
use pandu_infrastructure::cache::valkey_link::connect_client;
use pandu_infrastructure::db::repository::SeaOrmSessionRepository;

use crate::real_stack::RealStack;

pub async fn session_store(stack: &RealStack) -> CachedSessionStore {
    let cache = connect_client(&stack.valkey.url).await.unwrap();
    CachedSessionStore::new(
        SeaOrmSessionRepository::new(stack.database.clone()),
        ValkeySessionCache::new(cache),
    )
}
