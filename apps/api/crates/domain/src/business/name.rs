use std::fmt;

use thiserror::Error;

pub const BUSINESS_NAME_MIN_LETTERS: usize = 2;
pub const BUSINESS_NAME_MAX_LENGTH: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BusinessNameError {
    #[error("nama usaha tidak boleh kosong")]
    Empty,
    #[error("nama usaha minimal {BUSINESS_NAME_MIN_LETTERS} huruf")]
    TooFewLetters,
    #[error("nama usaha maksimal {BUSINESS_NAME_MAX_LENGTH} karakter")]
    TooLong,
    #[error("nama usaha tidak boleh berisi karakter kontrol")]
    ControlCharacter,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BusinessName(String);

impl BusinessName {
    pub fn parse(raw: &str) -> Result<Self, BusinessNameError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(BusinessNameError::Empty);
        }
        if name.chars().any(char::is_control) {
            return Err(BusinessNameError::ControlCharacter);
        }
        if name.chars().count() > BUSINESS_NAME_MAX_LENGTH {
            return Err(BusinessNameError::TooLong);
        }
        if name
            .chars()
            .filter(|character| character.is_alphabetic())
            .count()
            < BUSINESS_NAME_MIN_LETTERS
        {
            return Err(BusinessNameError::TooFewLetters);
        }
        Ok(Self(name.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BusinessName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
