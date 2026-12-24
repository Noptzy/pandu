use std::time::Duration;

use fred::prelude::{Client, Expiration, KeysInterface};
use pandu_domain::StorageError;
use pandu_domain::area::ScoredArea;
use pandu_domain::area::{FactorKey, Profile, ProfileWeights};
use pandu_domain::ports::ScoreCache;

use super::score_codec::{decode, encode};
use super::valkey_link::{bounded, connect_client, millis};

pub const SCORE_CACHE_TTL: Duration = Duration::from_mins(10);

#[derive(Clone)]
pub struct ValkeyScoreCache {
    client: Client,
    ttl_millis: i64,
}

#[must_use]
pub fn cache_key(profile: Profile) -> String {
    let weights = ProfileWeights::default_for(profile);
    let version = FactorKey::ALL
        .map(|key| weights.get(key).to_string())
        .join("-");
    format!("pandu:scores:v1:{}:{version}", profile.as_str())
}

fn unreadable(error: StorageError) -> StorageError {
    tracing::warn!(error = %error, "cached scores are unreadable");
    error
}

impl ValkeyScoreCache {
    pub async fn connect(url: &str, ttl: Duration) -> Result<Self, StorageError> {
        Ok(Self::with_client(connect_client(url).await?, ttl))
    }

    #[must_use]
    pub fn with_client(client: Client, ttl: Duration) -> Self {
        Self {
            client,
            ttl_millis: millis(ttl),
        }
    }
}

impl ScoreCache for ValkeyScoreCache {
    async fn get(&self, profile: Profile) -> Result<Option<Vec<ScoredArea>>, StorageError> {
        let stored: Option<String> = bounded(self.client.get(cache_key(profile))).await?;
        stored
            .map(|payload| decode(&payload))
            .transpose()
            .map_err(unreadable)
    }

    async fn put(&self, profile: Profile, areas: &[ScoredArea]) -> Result<(), StorageError> {
        let payload = encode(areas)?;
        bounded(self.client.set::<(), _, _>(
            cache_key(profile),
            payload,
            Some(Expiration::PX(self.ttl_millis)),
            None,
            false,
        ))
        .await
    }
}
