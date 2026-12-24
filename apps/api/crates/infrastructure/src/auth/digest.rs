use std::fmt::Write;

use sha2::{Digest, Sha256};

#[must_use]
pub fn sha256_hex(content: impl AsRef<[u8]>) -> String {
    Sha256::digest(content.as_ref())
        .iter()
        .fold(String::with_capacity(64), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}
