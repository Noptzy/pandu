use argon2::password_hash::phc::PasswordHash as PhcHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use argon2::{Algorithm, Argon2, Params, Version};

pub const MEMORY_KIB: u32 = 19 * 1024;
pub const ITERATIONS: u32 = 2;
pub const PARALLELISM: u32 = 1;
pub const KEY_BYTES: usize = 32;
pub const SALT_BYTES: usize = 16;

const PARAMETERS: Params = match Params::new(MEMORY_KIB, ITERATIONS, PARALLELISM, Some(KEY_BYTES)) {
    Ok(parameters) => parameters,
    Err(_) => panic!("argon2 parameters are fixed and valid"),
};

fn argon2() -> Argon2<'static> {
    Argon2::new(Algorithm::Argon2id, Version::V0x13, PARAMETERS)
}

#[must_use]
pub fn hash_blocking(secret: &str) -> Option<String> {
    let mut salt = [0u8; SALT_BYTES];
    rand::fill(&mut salt);
    argon2()
        .hash_password_with_salt(secret.as_bytes(), &salt)
        .ok()
        .map(|hash| hash.to_string())
}

#[must_use]
pub fn is_readable(encoded: &str) -> bool {
    PhcHash::new(encoded).is_ok()
}

#[must_use]
pub fn verify_blocking(secret: &str, encoded: &str) -> bool {
    PhcHash::new(encoded)
        .is_ok_and(|parsed| argon2().verify_password(secret.as_bytes(), &parsed).is_ok())
}
