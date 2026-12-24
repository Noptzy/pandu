use pandu_domain::ports::{HashError, PasswordHasher};
use pandu_domain::user::{Password, PasswordHash};

use super::argon2_parameters::{hash_blocking, is_readable, verify_blocking};
use super::hashing_limiter::{HashingLimiter, SLOT_WAIT, default_slots};

const DECOY_SECRET: &str = "kata sandi pengecoh untuk menyamakan waktu";

#[derive(Clone)]
pub struct Argon2Hasher {
    limiter: HashingLimiter,
    decoy: PasswordHash,
}

impl Argon2Hasher {
    pub async fn new(slots: Option<usize>) -> Result<Self, HashError> {
        let limiter = HashingLimiter::new(slots.unwrap_or_else(default_slots), SLOT_WAIT);
        let decoy = limiter
            .run(|| hash_blocking(DECOY_SECRET))
            .await?
            .and_then(|encoded| PasswordHash::new(encoded).ok())
            .ok_or(HashError::Failed)?;
        Ok(Self { limiter, decoy })
    }
}

impl PasswordHasher for Argon2Hasher {
    async fn hash(&self, password: &Password) -> Result<PasswordHash, HashError> {
        let secret = password.expose().to_owned();
        self.limiter
            .run(move || hash_blocking(&secret))
            .await?
            .and_then(|encoded| PasswordHash::new(encoded).ok())
            .ok_or(HashError::Failed)
    }

    async fn verify_or_decoy(
        &self,
        password: &Password,
        stored: Option<&PasswordHash>,
    ) -> Result<bool, HashError> {
        let secret = password.expose().to_owned();
        let encoded = stored.unwrap_or(&self.decoy).as_str().to_owned();
        if !is_readable(&encoded) {
            return Err(HashError::Failed);
        }
        let matched = self
            .limiter
            .run(move || verify_blocking(&secret, &encoded))
            .await?;
        Ok(matched && stored.is_some())
    }
}
