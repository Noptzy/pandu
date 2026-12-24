use std::time::Duration;

use fred::prelude::{Builder, Client, ClientLike, Config};
use pandu_application::area::scoring::score_areas;
use pandu_domain::area::{Profile, ScoredArea};
use pandu_infrastructure::cache::ValkeyScoreCache;
use pandu_testkit::{TestValkey, start_valkey, thirty_area_records};

pub fn board(profile: Profile) -> Vec<ScoredArea> {
    score_areas(profile, thirty_area_records()).expect("valid records")
}

pub async fn cache_with(ttl: Duration) -> (TestValkey, ValkeyScoreCache) {
    let valkey = start_valkey().await.expect("valkey container starts");
    let cache = ValkeyScoreCache::connect(&valkey.url, ttl)
        .await
        .expect("connects");
    (valkey, cache)
}

pub async fn raw_client(valkey: &TestValkey) -> Client {
    let config = Config::from_url(&valkey.url).expect("valid url");
    let client = Builder::from_config(config).build().expect("client builds");
    client.init().await.expect("raw client connects");
    client
}
