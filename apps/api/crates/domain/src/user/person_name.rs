use std::fmt;

use thiserror::Error;

pub const PERSON_NAME_MIN_LETTERS: usize = 2;
pub const PERSON_NAME_MAX_LENGTH: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum PersonNameError {
    #[error("nama tidak boleh kosong")]
    Empty,
    #[error("nama minimal {PERSON_NAME_MIN_LETTERS} huruf")]
    TooFewLetters,
    #[error("nama maksimal {PERSON_NAME_MAX_LENGTH} karakter")]
    TooLong,
    #[error("nama tidak boleh berisi karakter kontrol")]
    ControlCharacter,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersonName(String);

impl PersonName {
    pub fn parse(raw: &str) -> Result<Self, PersonNameError> {
        let name = raw.trim();
        if name.is_empty() {
            return Err(PersonNameError::Empty);
        }
        if name.chars().any(char::is_control) {
            return Err(PersonNameError::ControlCharacter);
        }
        if name.chars().count() > PERSON_NAME_MAX_LENGTH {
            return Err(PersonNameError::TooLong);
        }
        if name
            .chars()
            .filter(|character| character.is_alphabetic())
            .count()
            < PERSON_NAME_MIN_LETTERS
        {
            return Err(PersonNameError::TooFewLetters);
        }
        Ok(Self(name.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    #[must_use]
    pub fn first_name(&self) -> &str {
        self.0.split_whitespace().next().unwrap_or(&self.0)
    }
}

impl fmt::Display for PersonName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
