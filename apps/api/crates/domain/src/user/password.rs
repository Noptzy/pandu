use std::fmt;

use thiserror::Error;

pub const PASSWORD_MIN_LENGTH: usize = 12;
pub const PASSWORD_MAX_LENGTH: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PasswordError {
    #[error("kata sandi tidak boleh kosong atau hanya spasi")]
    Blank,
    #[error("kata sandi minimal {PASSWORD_MIN_LENGTH} karakter")]
    TooShort,
    #[error("kata sandi maksimal {PASSWORD_MAX_LENGTH} karakter")]
    TooLong,
}

pub struct Password(String);

impl Password {
    pub fn parse(raw: &str) -> Result<Self, PasswordError> {
        if raw.trim().is_empty() {
            return Err(PasswordError::Blank);
        }
        let length = raw.chars().count();
        if length < PASSWORD_MIN_LENGTH {
            return Err(PasswordError::TooShort);
        }
        if length > PASSWORD_MAX_LENGTH {
            return Err(PasswordError::TooLong);
        }
        Ok(Self(raw.to_owned()))
    }

    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(***)")
    }
}
